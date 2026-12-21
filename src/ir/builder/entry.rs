//! Entry normalization: the entry block must not be a jump target.
//!
//! This is the LLVM/MLIR convention. SSA construction has to place the initial
//! definitions of arguments (and `undef`s) on the function-entry edge, and a
//! loop header that is also the entry has no block to hold them. Enforcing
//! the invariant once here lets every later pass assume it.

use ahash::HashSet;
use bril_rs::{Code, EffectOps, Instruction};

/// Prepends `entry: jmp .<first-label>` when the function's first label is
/// the target of some `jmp`/`br`. Otherwise returns `code` untouched.
pub fn normalize_entry(mut code: Vec<Code>) -> Vec<Code> {
    let Some(header) = jumped_to_entry_label(&code) else {
        return code;
    };

    // Prepend a label and a jump instead of renumbering afterwards.
    // BlockSplitter::split() assigns ids positionally, so this flows
    // through the normal path with no special cases, and the explicit
    // `jmp` keeps the block non-empty (the splitter drops empty blocks).
    let entry = fresh_label(&code);
    code.splice(
        0..0,
        [
            Code::Label {
                label: entry,
                pos: None,
            },
            jump_to(header),
        ],
    );

    code
}

/// The function's opening label, if anything jumps back to it.
fn jumped_to_entry_label(code: &[Code]) -> Option<String> {
    let Some(Code::Label { label, .. }) = code.first() else {
        return None;
    };

    code.iter()
        .any(|item| jumps_to(item, label))
        .then(|| label.clone())
}

fn jumps_to(item: &Code, target: &str) -> bool {
    matches!(
        item,
        Code::Instruction(Instruction::Effect {
            op: EffectOps::Jump | EffectOps::Branch,
            labels,
            ..
        }) if labels.iter().any(|label| label == target)
    )
}

fn jump_to(label: String) -> Code {
    Code::Instruction(Instruction::Effect {
        op: EffectOps::Jump,
        args: Vec::new(),
        funcs: Vec::new(),
        labels: vec![label],
        pos: None,
    })
}

/// `entry`, then `entry1`, `entry2`, ... until the name is unused.
fn fresh_label(code: &[Code]) -> String {
    let taken: HashSet<&str> = code
        .iter()
        .filter_map(|item| match item {
            Code::Label { label, .. } => Some(label.as_str()),
            Code::Instruction(_) => None,
        })
        .collect();

    // `taken` holds at most `taken.len()` names, so one of the
    // `taken.len() + 1` candidates below is always free.
    std::iter::once("entry".to_owned())
        .chain((1..=taken.len()).map(|n| format!("entry{n}")))
        .find(|name| !taken.contains(name.as_str()))
        .expect("pigeonhole: more candidates than taken names")
}
