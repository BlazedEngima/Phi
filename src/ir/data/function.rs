//! [`FunctionCFG`]: the blocks, labels and edges of a single function.
//!
//! Also provides the conversion back to [`bril_rs::Function`] and a
//! Graphviz rendering for debugging.

use std::fmt::{Debug, Display, Formatter, Result};

use ahash::HashMap;
use bril_rs::{Argument, Code, EffectOps, Function, Instruction, Position, Type};

use crate::ir::{BasicBlock, BlockId, Graph, Label};

/// The CFG of one function: blocks in layout order plus their labels.
///
/// Edges are stored on the blocks but owned here, and they are derived data.
/// A pass that changes a terminator's targets or the set of blocks must call
/// [`build_edges`](Self::build_edges) afterwards; a pass that only edits
/// non-terminator instructions does not need to.
#[derive(Default, Clone)]
pub struct FunctionCFG {
    name: String,
    args: Vec<Argument>,
    return_type: Option<Type>,
    pos: Option<Position>,
    /// Blocks in layout order. A block's id is its index.
    blocks: Vec<BasicBlock>,
    /// A parallel vector keyed by id: ids are indices, so the
    /// lookup is direct and the two collections cannot drift apart.
    /// `labels[i]` is the source label of `blocks[i]`, if it has one.
    labels: Vec<Option<Label>>,
}

impl FunctionCFG {
    #[must_use]
    pub const fn new(
        name: String,
        args: Vec<Argument>,
        return_type: Option<Type>,
        pos: Option<Position>,
    ) -> Self {
        Self {
            name,
            args,
            return_type,
            pos,
            blocks: Vec::new(),
            labels: Vec::new(),
        }
    }

    /// Appends a block and assigns it the next id.
    pub fn push_block(&mut self, label: Option<Label>, instrs: Vec<Instruction>) {
        let id = BlockId(self.blocks.len());
        self.blocks.push(BasicBlock::new(id, instrs));
        self.labels.push(label);
    }

    #[must_use]
    pub fn get_block(&self, id: BlockId) -> Option<&BasicBlock> {
        self.blocks.get(id.index())
    }

    #[must_use]
    pub fn get_blocks(&self) -> &[BasicBlock] {
        &self.blocks
    }

    pub fn get_blocks_mut(&mut self) -> &mut [BasicBlock] {
        &mut self.blocks
    }

    #[must_use]
    pub fn get_label(&self, id: BlockId) -> Option<&Label> {
        self.labels.get(id.index())?.as_ref()
    }

    #[must_use]
    pub fn get_args(&self) -> &[Argument] {
        &self.args
    }

    /// Recomputes every successor and predecessor edge from the terminators.
    pub fn build_edges(&mut self) {
        let label_to_id = Self::label_index(&self.labels);
        let num_blocks = self.blocks.len();

        for (idx, block) in self.blocks.iter_mut().enumerate() {
            Self::fill_successors(block, idx, num_blocks, &label_to_id);
        }

        self.link_predecessors();
    }

    /// Built on demand instead of stored: it is only needed while wiring edges,
    /// and a cached copy would go stale whenever blocks change.
    fn label_index(labels: &[Option<Label>]) -> HashMap<&str, BlockId> {
        labels
            .iter()
            .enumerate()
            .filter_map(|(idx, label)| Some((label.as_ref()?.name.as_str(), BlockId(idx))))
            .collect()
    }

    /// Overwrites `block.successors` from its last instruction.
    fn fill_successors(
        block: &mut BasicBlock,
        idx: usize,
        num_blocks: usize,
        label_to_id: &HashMap<&str, BlockId>,
    ) {
        let last = block
            .instrs
            .last()
            .expect("Instruction vector in Block should not be empty");

        // Clear-and-refill (rather than reassign) keeps the allocation across
        // repeated `build_edges` calls.
        block.successors.clear();

        match Flow::of(last) {
            Flow::Targets(labels) => {
                block
                    .successors
                    .extend(labels.iter().map(|label| resolve(label, label_to_id)));
            }

            Flow::Fallthrough if idx + 1 < num_blocks => {
                block.successors.push(BlockId(idx + 1));
            }

            // The last block falling through has no successor: the function just ends.
            Flow::Fallthrough | Flow::Exit => {}
        }
    }

    /// Recomputes every block's predecessors from the current successors.
    /// Clears existing lists first, so it is safe to call at any time.
    /// Predecessors come out in ascending id order.
    fn link_predecessors(&mut self) {
        for block in &mut self.blocks {
            block.predecessors.clear();
        }

        for idx in 0..self.blocks.len() {
            // Taking the list lets us push into other blocks (or this one, for
            // a self-loop) while iterating it. It is a pointer move, not an allocation.
            let successors = std::mem::take(&mut self.blocks[idx].successors);

            for &successor in &successors {
                self.blocks[successor.index()]
                    .predecessors
                    .push(BlockId(idx));
            }

            self.blocks[idx].successors = successors;
        }
    }
}

/// Where control goes after a block's last instruction.
///
/// Classified once so `fill_successors` reads as a table. This is the only
/// place that knows which opcodes affect control flow; keep it in sync with
/// `is_terminator` in the builder, which decides where blocks end.
enum Flow<'a> {
    /// Jumps or branches to these labels.
    Targets(&'a [String]),
    /// Leaves the function.
    Exit,
    /// Continues into the next block in layout order.
    Fallthrough,
}

impl Flow<'_> {
    fn of(instr: &Instruction) -> Flow<'_> {
        match instr {
            Instruction::Effect {
                op: EffectOps::Jump | EffectOps::Branch,
                labels,
                ..
            } => Flow::Targets(labels),
            Instruction::Effect {
                op: EffectOps::Return,
                ..
            } => Flow::Exit,
            _ => Flow::Fallthrough,
        }
    }
}

/// A jump to an unknown label is malformed input rather than a recoverable
/// state, so this panics and names the label to make the bad program easy to
/// find.
fn resolve(label: &str, label_to_id: &HashMap<&str, BlockId>) -> BlockId {
    label_to_id
        .get(label)
        .copied()
        .unwrap_or_else(|| panic!("jump to undefined label `{label}`"))
}

/// Full debugging information of Function
impl Debug for FunctionCFG {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        for (block, label) in self.blocks.iter().zip(&self.labels) {
            let id = block.id();

            match label {
                Some(label) => writeln!(f, "BB{id} ({label}):")?,
                None => writeln!(f, "BB{id}:")?,
            }

            writeln!(f, "{block}")?;
        }

        Ok(())
    }
}

/// Graphviz representation of Function for visualization
///
/// Node names are quoted because Bril labels may contain dots (`while.cond`),
/// which are not valid bare DOT identifiers.
impl Display for FunctionCFG {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        writeln!(f, "digraph {} {{", self.name)?;
        writeln!(f, "    node [shape=box];")?;
        writeln!(f)?;

        for block in &self.blocks {
            write!(f, "    \"{}\" [label=\"", Graph::name(self, block.id()))?;

            for instr in &block.instrs {
                write!(f, "{instr}\\l")?;
            }

            writeln!(f, "\"];")?;
        }

        for block in &self.blocks {
            let from = Graph::name(self, block.id());

            for &successor in block.successors() {
                writeln!(f, "    \"{from}\" -> \"{}\";", Graph::name(self, successor))?;
            }
        }

        writeln!(f, "}}")
    }
}

/// Lowers back to Bril's flat instruction list.
///
/// Labels are re-emitted from the label table, so fall-through blocks stay
/// anonymous and the output only gains labels the program already had (plus
/// the `entry` block from the builder, if one was needed).
impl From<FunctionCFG> for Function {
    fn from(cfg: FunctionCFG) -> Self {
        let FunctionCFG {
            name,
            args,
            return_type,
            pos,
            blocks,
            labels,
        } = cfg;

        // Each block is its optional label followed by its instructions.
        let instrs = blocks
            .into_iter()
            .zip(labels)
            .flat_map(|(block, label)| {
                let label = label.map(|label| Code::Label {
                    label: label.name,
                    pos: label.position,
                });

                label
                    .into_iter()
                    .chain(block.instrs.into_iter().map(Code::Instruction))
            })
            .collect();

        Self {
            args,
            instrs,
            name,
            pos,
            return_type,
        }
    }
}

impl Graph for FunctionCFG {
    // Always block 0. The builder guarantees nothing jumps back to it, so passes
    // may place entry-only code (argument setup, `undef`s) at the end of this block.
    fn entry(&self) -> BlockId {
        BlockId(0)
    }

    fn num_blocks(&self) -> usize {
        self.blocks.len()
    }

    fn successors(&self, b: BlockId) -> impl DoubleEndedIterator<Item = BlockId> {
        self.blocks[b.index()].successors().iter().copied()
    }

    fn predecessors(&self, b: BlockId) -> impl DoubleEndedIterator<Item = BlockId> {
        self.blocks[b.index()].predecessors().iter().copied()
    }

    fn label(&self, b: BlockId) -> Option<&str> {
        self.get_label(b).map(|label| label.name.as_str())
    }
}
