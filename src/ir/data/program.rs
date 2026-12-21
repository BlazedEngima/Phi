//! [`ProgramCFG`]: all functions of a program as CFGs.

use bril_rs::Program;

use std::fmt::{Debug, Display, Formatter, Result};

use crate::ir::FunctionCFG;

/// Every function of a program lowered to its own CFG.
///
/// Functions are analysed and transformed independently: no inter-procedural
/// edges are modelled, so calls are opaque effects to every pass.
#[derive(Default, Clone)]
pub struct ProgramCFG {
    functions: Vec<FunctionCFG>,
}

impl ProgramCFG {
    pub fn insert_function_cfg(&mut self, function_cfg: FunctionCFG) {
        self.functions.push(function_cfg);
    }

    #[must_use]
    pub fn get_functions(&self) -> &[FunctionCFG] {
        &self.functions
    }

    pub fn get_functions_mut(&mut self) -> &mut [FunctionCFG] {
        &mut self.functions
    }
}

/// Full debugging information of Program
impl Debug for ProgramCFG {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        for func in &self.functions {
            writeln!(f, "{func:?}")?;
        }
        Ok(())
    }
}

impl Display for ProgramCFG {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        for func in &self.functions {
            writeln!(f, "{func}")?;
        }

        Ok(())
    }
}

impl From<ProgramCFG> for Program {
    fn from(cfg: ProgramCFG) -> Self {
        Self {
            functions: cfg.functions.into_iter().map(Into::into).collect(),
        }
    }
}
