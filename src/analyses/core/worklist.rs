//! The iterative worklist solver.
//!
//! Blocks are re-queued whenever the fact they propagate changes, until a
//! fixed point is reached.

use std::{collections::VecDeque, fmt::Display};

use ahash::HashSet;

use crate::{
    analyses::core::{DataFlowAnalysisTrait, DataFlowDirection, DataFlowDomain, DataFlowResult},
    ir::{BasicBlock, BlockId, FunctionCFG, ProgramCFG},
};

/// Iterative fixed-point solver shared by every analysis.
///
/// Direction-specific behavior lives in [`DataFlowDirection`], while
/// analysis-specific initialization and transfer semantics live in
/// [`DataFlowAnalysisTrait`], so the loop reads the same for forward
/// and backward problems: merge the facts from `sources`, apply the
/// transfer function, and requeue `targets` when the propagated fact
/// changed.
pub struct WorkList;

impl WorkList {
    pub fn run<T, D>(cfg: &ProgramCFG, analysis: &T) -> Vec<DataFlowResult<T::Domain>>
    where
        D: DataFlowDirection,
        T: DataFlowAnalysisTrait<D>,
    {
        let mut result = Vec::new();

        for func in cfg.get_functions() {
            result.push(Self::analyze(func, analysis));
        }

        result
    }

    fn analyze<T, D>(func: &FunctionCFG, analysis: &T) -> DataFlowResult<T::Domain>
    where
        D: DataFlowDirection,
        T: DataFlowAnalysisTrait<D>,
    {
        let mut result = DataFlowResult {
            in_facts: Vec::default(),
            out_facts: Vec::default(),
        };

        let mut worklist = VecDeque::new();
        // Membership set so a block sits in the queue at most once at a time.
        let mut queued = HashSet::default();

        let initial = Self::init(func, analysis, &mut result, &mut worklist, &mut queued);

        // Terminates because domains are finite-height lattices, transfer functions
        // are monotone, and `merge` only moves facts in one direction.
        while let Some(block_id) = worklist.pop_front() {
            queued.remove(&block_id);

            let block = func
                .get_block(block_id)
                .expect("Found block id with no matching basic block.");

            // Calculate:
            // Direction::Forward => IN[B]
            // Direction::Bakcward => OUT[B]
            let source = Self::merge(&result, analysis, func, block, &initial);

            // Calculate with the transfer function:
            // Direction::Forward => OUT[B]
            // Direction::Bakcward => IN[B]
            let target = analysis.transfer(block, &source);

            let output_changed = D::update_facts(&mut result, block_id, source, target);

            if output_changed {
                for &successor in D::targets(block) {
                    if queued.insert(successor) {
                        worklist.push_back(successor);
                    }
                }
            }
        }
        result
    }

    /// Initialize the fact vectors and worklist.
    fn init<T, D>(
        func: &FunctionCFG,
        analysis: &T,
        result: &mut DataFlowResult<T::Domain>,
        worklist: &mut VecDeque<BlockId>,
        queued: &mut HashSet<BlockId>,
    ) -> T::Domain
    where
        D: DataFlowDirection,
        T: DataFlowAnalysisTrait<D>,
    {
        let initial = analysis.initial(func);

        // Fact vectors are indexed directly by BlockId, and BlockIds are
        // assigned in function layout order. Keep storage order independent
        // of the direction-specific order used to schedule the first visits.
        for _ in func.get_blocks() {
            result.in_facts.push(initial.clone());
            result.out_facts.push(initial.clone());
        }

        // Visiting every block once establishes facts even for disconnected
        // regions; subsequent visits are driven only by changed dependencies.
        // Forward analyses start near the entry, backward analyses near exits.
        for block in D::initial_worklist_order(func.get_blocks()) {
            worklist.push_back(block.id());
            queued.insert(block.id());
        }

        initial
    }

    /// Merge all neighbors of a block depending on direction
    /// Forward:
    /// <code>in_facts[block_id] = merge(out_facts[p] for every predecessor p of block)</code>
    ///
    /// Backward:
    /// <code>out_facts[block_id] = merge(in_facts[p] for every successor p of block)</code>
    fn merge<T, D>(
        result: &DataFlowResult<T::Domain>,
        analysis: &T,
        func: &FunctionCFG,
        block: &BasicBlock,
        initial: &T::Domain,
    ) -> T::Domain
    where
        D: DataFlowDirection,
        T: DataFlowAnalysisTrait<D>,
    {
        // Boundary conditions describe the externally known state at a
        // distinguished block. They are authoritative, rather than another
        // predecessor contribution to be joined with a loop back-edge.
        if let Some(boundary) = analysis.boundary(func, block) {
            return boundary;
        }

        let facts = D::fact_dependency(result);
        let mut sources = D::sources(block).iter();

        // Seed from the first real source instead of `initial`: the initial
        // fact is not necessarily the identity element for this domain's join
        // (intersection-based must analyses are the important counterexample).
        let Some(&first) = sources.next() else {
            return initial.clone();
        };

        let mut input = facts[first.index()].clone();

        for &neighbor in sources {
            input.merge(&facts[neighbor.index()]);
        }

        input
    }

    pub fn print<D: Display>(cfg: &ProgramCFG, dfa_result: &[DataFlowResult<D>]) {
        for (idx, item) in dfa_result.iter().enumerate() {
            let func_cfg = &cfg.get_functions()[idx];
            item.print_with_header_names(func_cfg);
        }
    }
}
