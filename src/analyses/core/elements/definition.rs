//! [`Definition`]: a variable assignment identified by block and instruction
//! index.

use std::fmt::{Debug, Display, Formatter, Result};

use crate::{analyses::core::DataFlowElement, ir::BlockId};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Definition {
    pub variable: String,
    pub block_id: BlockId,
    pub instruction_index: usize,
}

impl DataFlowElement for Definition {}

// Displays as the bare variable name because that is what the snapshots
// print, so two definitions of one variable look identical in output even
// though they are distinct set elements.
impl Display for Definition {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{}", self.variable)
    }
}
