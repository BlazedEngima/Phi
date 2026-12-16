//! Passes that rewrite a `ProgramCFG` in place.
//!
//! Every pass exposes `run(&mut ProgramCFG)`.

mod lvn;
mod tdce;

pub use lvn::LocalValueNumbering;
pub use tdce::DeadCodeElimination;
