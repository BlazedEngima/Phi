//! The control-flow graph representation of a Bril program.
//!
//! This module owns the data structures and their invariants, such as
//! keeping successor and predecessor edges consistent. Algorithms that
//! compute facts about the graph belong in [`crate::analyses`].

mod block;
mod builder;
mod function;
mod id;
mod label;
mod program;
mod traits;

pub use block::BasicBlock;
pub use builder::CFGBuilder;
pub use function::FunctionCFG;
pub use id::BlockId;
pub use label::Label;
pub use program::ProgramCFG;
pub(crate) use traits::Graph;
