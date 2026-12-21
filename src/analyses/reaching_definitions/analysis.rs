//! Transfer function and instruction handling for this analysis.

use bril_rs::Instruction;

use crate::{
    analyses::{
        core::{DataFlowAnalysisTrait, Forward, elements::Definition},
        reaching_definitions::domain::ReachingDefinitions,
    },
    ir::BasicBlock,
};

#[derive(Default, Debug, Copy, Clone)]
pub struct ReachingDefinitionsAnalysis;

impl ReachingDefinitionsAnalysis {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    const fn get_var_destination(instr: &Instruction) -> Option<&str> {
        match instr {
            Instruction::Constant { dest, .. } | Instruction::Value { dest, .. } => {
                Some(dest.as_str())
            }
            Instruction::Effect { .. } => None,
        }
    }
}

impl DataFlowAnalysisTrait<Forward> for ReachingDefinitionsAnalysis {
    type Domain = ReachingDefinitions;

    fn init(&self) -> Self::Domain {
        ReachingDefinitions::default()
    }

    fn transfer(&self, block: &BasicBlock, input: &Self::Domain) -> Self::Domain {
        let mut output = input.clone();

        for (index, instruction) in block.instrs.iter().enumerate() {
            let Some(variable) = Self::get_var_destination(instruction) else {
                continue;
            };

            // Kill, then generate, per instruction. Doing both in program order also
            // handles several definitions of one variable inside a single block.
            output.definitions.retain(|def| def.variable != variable);

            output.definitions.insert(Definition {
                variable: variable.to_string(),
                block_id: block.id(),
                instruction_index: index,
            });
        }

        output
    }
}
