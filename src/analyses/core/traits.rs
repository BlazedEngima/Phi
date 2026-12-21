//! Traits that define a dataflow analysis: elements, values, domains,
//! directions and the analysis itself.

use std::{
    fmt::{Debug, Display},
    hash::Hash,
};

use crate::{
    analyses::core::DataFlowResult,
    ir::{BasicBlock, BlockId, FunctionCFG},
};

/// Used to define a type as an element of a data flow analysis
/// Is usually encapsulated within a [`DataFlowDomain`]
/// e.g. Definition in reaching definitions
pub trait DataFlowElement: Hash + Eq + PartialEq + Display + Debug + Default {}

/// Used to define a value associated with an element of a data flow analysis
/// Is usually encapsulated within a [`DataFlowDomain`]
/// e.g. [`ConstantState`](crate::analyses::core::elements::ConstantState) in constant propagation
pub trait DataFlowValue: Clone + Eq + PartialEq + Display + Debug + Default {}

pub trait DataFlowDirection {
    /// The source of information for the current block
    ///
    /// Forward: predecessors
    /// Backward: sucessors
    fn sources(block: &BasicBlock) -> &[BlockId];

    /// The target blocks to propagate information to
    ///
    /// Forward: sucessors
    /// Backward: predecessors
    fn targets(block: &BasicBlock) -> &[BlockId];

    /// Returns the collection of artifacts to read from the flow dependencies.
    ///
    /// Forward: OUT facts.
    /// Backward: IN facts.
    fn fact_dependency<D: DataFlowDomain>(result: &DataFlowResult<D>) -> &[D];

    /// Determines the order in which basic blocks are initially processed.
    /// This affects convergence performance, not the resulting fixed point.
    ///
    /// Forward: Entry-to-exit order.
    /// Backward: Exit-to-entry order.
    fn initial_worklist_order(blocks: &[BasicBlock]) -> impl Iterator<Item = &BasicBlock>;

    /// Updates the current block's IN and OUT facts.
    ///
    /// Returns whether the fact relevant to propagation has changed.
    fn update_facts<D: DataFlowDomain>(
        result: &mut DataFlowResult<D>,
        block_id: BlockId,
        source: D,
        target: D,
    ) -> bool;
}

/// Defines the domain in which the data flow analysis operates
/// Is usually a container struct that stores [`DataFlowElement`]s
pub trait DataFlowDomain: Eq + Clone + PartialEq + Display + Debug + Default {
    fn merge(&mut self, other: &Self);
}

/// Defines the data flow analysis
pub trait DataFlowAnalysisTrait<D: DataFlowDirection>: Debug + Clone + Copy {
    type Domain: DataFlowDomain;

    /// Initializes the dataflow artifacts for a basic block.
    fn initial(&self, _func: &FunctionCFG) -> Self::Domain {
        Self::Domain::default()
    }

    /// Returns the boundary condition for a block, if one exists.
    fn boundary(&self, _func: &FunctionCFG, _block: &BasicBlock) -> Option<Self::Domain> {
        None
    }

    fn transfer(&self, curr_block: &BasicBlock, input: &Self::Domain) -> Self::Domain;
}
