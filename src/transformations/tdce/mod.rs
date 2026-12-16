//! Total dead code elimination: removes assignments whose results are never
//! used, including assignments overwritten before use, within each block.

mod core;

pub use core::DeadCodeElimination;
