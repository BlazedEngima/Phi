//! Construction of a [`ProgramCFG`] from a [`bril_rs::Program`].
//!
//! Pipeline per function: normalize the entry, split into basic blocks,
//! then wire edges. The entry block is guaranteed to have no predecessors.

mod entry;
mod split;

use bril_rs::{Function, Program};

use crate::ir::{FunctionCFG, ProgramCFG};

pub struct CFGBuilder;

impl CFGBuilder {
    #[must_use]
    pub fn run(program: Program) -> ProgramCFG {
        let mut program_cfg = ProgramCFG::default();

        for function in program.functions {
            program_cfg.insert_function_cfg(Self::build_function(function));
        }

        program_cfg
    }

    fn build_function(function: Function) -> FunctionCFG {
        let cfg = FunctionCFG::new(
            function.name,
            function.args,
            function.return_type,
            function.pos,
        );

        // Order matters: normalization may prepend a label and a jump, splitting then
        // consumes labels to name blocks, and edges can only be resolved once every
        // block has its final id.
        let code = entry::normalize_entry(function.instrs);
        let mut cfg = split::BlockSplitter::new(cfg).split(code);
        cfg.build_edges();

        cfg
    }
}
