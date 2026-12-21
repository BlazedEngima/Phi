//! [`BasicBlock`]: a straight-line instruction sequence plus its CFG edges.
//!
//! Instructions are freely editable. Edges are owned by
//! [`FunctionCFG`](crate::ir::FunctionCFG), which recomputes them from the
//! terminators in `build_edges`; call that after changing a terminator's
//! targets or adding or removing blocks.

use std::fmt::{Display, Formatter, Result};

use bril_rs::Instruction;

use crate::ir::BlockId;

#[derive(Default, Debug, Clone)]
pub struct BasicBlock {
    id: BlockId,
    /// Instructions in execution order.
    pub instrs: Vec<Instruction>,
    pub(super) successors: Vec<BlockId>,
    pub(super) predecessors: Vec<BlockId>,
}

impl BasicBlock {
    pub(super) const fn new(id: BlockId, instrs: Vec<Instruction>) -> Self {
        Self {
            id,
            instrs,
            successors: Vec::new(),
            predecessors: Vec::new(),
        }
    }

    #[must_use]
    pub const fn id(&self) -> BlockId {
        self.id
    }

    #[must_use]
    pub fn successors(&self) -> &[BlockId] {
        &self.successors
    }

    #[must_use]
    pub fn predecessors(&self) -> &[BlockId] {
        &self.predecessors
    }
}

/// Full debugging information of Block
impl Display for BasicBlock {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        writeln!(f, "  instructions:")?;

        for instr in &self.instrs {
            writeln!(f, "    {instr}")?;
        }

        let successors: Vec<String> = self.successors.iter().map(ToString::to_string).collect();

        writeln!(f)?;
        writeln!(f, "  successors: [{}]", successors.join(", "))
    }
}
