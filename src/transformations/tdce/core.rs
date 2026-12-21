//! The TDCE driver: applies per-block elimination across every function.

use ahash::HashSet;
use bril_rs::Instruction;

use crate::{common::types::BitSet, ir::ProgramCFG};

pub struct DeadCodeElimination;

impl DeadCodeElimination {
    pub fn run(program: &mut ProgramCFG) {
        let mut live = HashSet::default();

        for function in program.get_functions_mut() {
            for block in function.get_blocks_mut() {
                Self::eliminate(&mut block.instrs, &mut live);
            }
        }
    }

    fn eliminate(instrs: &mut Vec<Instruction>, live: &mut HashSet<String>) {
        let keep = Self::find_kept(instrs, live);

        let mut idx = 0;
        instrs.retain(|_| {
            let kept = keep.is_keep(idx);
            idx += 1;
            kept
        });
    }

    /// Walks the block backwards, keeping effects and any definition whose
    /// result is read later in the block.
    fn find_kept(instrs: &[Instruction], live: &mut HashSet<String>) -> BitSet {
        live.clear();
        let mut keep = BitSet::new_all_false(instrs.len());

        for (idx, instr) in instrs.iter().enumerate().rev() {
            match instr {
                Instruction::Effect { args, .. } => {
                    keep.mark_keep(idx);
                    live.extend(args.iter().cloned());
                }

                Instruction::Constant { dest, .. } | Instruction::Value { dest, .. } => {
                    // Only a live definition is kept. It also kills earlier
                    // definitions of `dest` and makes its own arguments live.
                    if live.remove(dest.as_str()) {
                        keep.mark_keep(idx);

                        if let Instruction::Value { args, .. } = instr {
                            live.extend(args.iter().cloned());
                        }
                    }
                }
            }
        }

        keep
    }
}
