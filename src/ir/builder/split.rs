//! Splits a function's instruction stream into basic blocks.
//!
//! A block ends at a terminator (`jmp`/`br`/`ret`) or where a label begins the
//! next one. Labels are attached to the block they precede and live in the
//! CFG's label table, not in the instruction list.

use bril_rs::{Code, EffectOps, Instruction, Position};

use crate::ir::{FunctionCFG, Label};

/// Accumulates instructions (and the label that named them) and flushes
/// both into the CFG together.
pub struct BlockSplitter {
    cfg: FunctionCFG,
    pending: Vec<Instruction>,
    pending_label: Option<Label>,
}

impl BlockSplitter {
    pub const fn new(cfg: FunctionCFG) -> Self {
        Self {
            cfg,
            pending: Vec::new(),
            pending_label: None,
        }
    }

    pub fn split(mut self, code: Vec<Code>) -> FunctionCFG {
        for item in code {
            match item {
                Code::Instruction(instr) => self.push_instruction(instr),
                Code::Label { label, pos } => self.start_labeled_block(label, pos),
            }
        }

        self.close_block();
        self.cfg
    }

    fn push_instruction(&mut self, instr: Instruction) {
        let ends_block = is_terminator(&instr);
        self.pending.push(instr);

        if ends_block {
            self.close_block();
        }
    }

    /// A label begins a new block: flush the pending one, then remember the
    /// label for the block that follows.
    fn start_labeled_block(&mut self, name: String, position: Option<Position>) {
        self.close_block();
        self.pending_label = Some(Label { name, position });
    }

    /// Moves the pending instructions and label into the CFG. Empty blocks
    /// are dropped, and their label carries over to the next block.
    fn close_block(&mut self) {
        if self.pending.is_empty() {
            return;
        }

        let instrs = std::mem::take(&mut self.pending);
        self.cfg.push_block(self.pending_label.take(), instrs);
    }
}

/// Must agree with `Flow::of` in `ir/data/function.rs`: ending a block at exactly
/// these instructions is what lets `build_edges` read a block's control flow
/// off its last instruction alone.
const fn is_terminator(instr: &Instruction) -> bool {
    matches!(
        instr,
        Instruction::Effect {
            op: EffectOps::Jump | EffectOps::Branch | EffectOps::Return,
            ..
        }
    )
}
