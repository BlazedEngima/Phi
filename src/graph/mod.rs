//! Structural algorithms over the CFG defined in [`crate::ir`].
//!
//! Everything here is a pure function of a [`FunctionCFG`](crate::ir::FunctionCFG). Results are
//! owned values that are *not* stored in the CFG, so any transformation
//! that changes the graph must recompute them.
//!
//! These algorithms do not use the dataflow framework in
//! [`crate::analyses`]; they depend on graph shape, not on instruction
//! semantics.

mod algorithms;
mod dom;

pub use dom::{DomPass, DominanceFrontier, DominatorTree, Dominators};
