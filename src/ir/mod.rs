//! The control-flow graph representation of a Bril program.
//!
//! This module owns the data structures and their invariants, such as
//! keeping successor and predecessor edges consistent. Algorithms that
//! compute facts about the graph belong in [`crate::analyses`].

mod builder;
mod data;
mod traits;

pub use builder::CFGBuilder;
pub use data::{BasicBlock, BlockId, FunctionCFG, Label, ProgramCFG};
pub(crate) use traits::Graph;
