//! Passes that rewrite a `ProgramCFG` in place.
//!
//! Every pass exposes `run(&mut ProgramCFG)`.

mod lvn;
mod ssa;
mod tdce;

pub use lvn::LocalValueNumbering;
pub use ssa::{FromSSA, IntoSSA};
pub use tdce::DeadCodeElimination;
