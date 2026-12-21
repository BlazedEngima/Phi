//! A compiler optimization backend for [Bril](https://capra.cs.cornell.edu/bril/).
//!
//! The crate is layered, and each layer depends only on the ones before it:
//!
//! - [`common`]: shared value types and pure operations (constants, folding, bitsets).
//! - [`ir`]: the control-flow graph representation and its construction.
//! - [`graph`]: structural algorithms over the CFG (traversals, dominators, frontiers).
//! - [`analyses`]: dataflow analyses built on a generic worklist framework.
//! - [`transformations`]: passes that rewrite or change the program/CFG (SSA, LVN, TDCE).
//! - [`parser`]: command-line module selection.

pub mod analyses;
pub mod common;
pub mod graph;
pub mod ir;
pub mod parser;
pub mod transformations;
