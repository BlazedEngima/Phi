//! The TDCE driver: applies per-block elimination across every function.
//!
//! The pass is purely local to each block: only uses inside the block keep a
//! definition alive. See the TODO in `find_kept` for the consequence.

use ahash::HashSet;
use bril_rs::Instruction;

use crate::{common::types::BitSet, ir::ProgramCFG};

pub struct DeadCodeElimination;

impl DeadCodeElimination {
    pub fn run(program: &mut ProgramCFG) {
        // One set reused for every block; `find_kept` clears it, so we pay for the
        // allocation once instead of per block.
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
        // TODO: `live` is reset per block, so a definition that is only read in a
        // later block is treated as dead. The snapshots in test/tdce expect such
        // definitions to survive. Seed this set with the block's live-out variables
        // (LiveVariablesAnalysis) before relying on this pass across blocks.
        live.clear();
        let mut keep = BitSet::new_all_false(instrs.len());

        for (idx, instr) in instrs.iter().enumerate().rev() {
            match instr {
                Instruction::Effect { args, .. } => {
                    // Effects are never removed: they are the roots that make values live.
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
