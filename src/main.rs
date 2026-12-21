use std::{
    fs,
    io::{Read, stdin},
    path::PathBuf,
};

use argh::FromArgs;
use bril_compiler::{
    ir::CFGBuilder,
    parser::Modules,
    transformations::{DeadCodeElimination, LocalValueNumbering},
};
use bril_rs::{Program, load_program_from_read};
use snafu::{ResultExt, Whatever};

#[derive(FromArgs)]
/// Generates a CFG from Bril's canonical JSON representation
#[argh(help_triggers("-h", "--help", "help"))]
struct Opts {
    /// input Bril file: omit for stdin
    #[argh(positional)]
    input_path: Option<PathBuf>,

    /// active module letters, e.g., -m ct
    #[argh(option, short = 'm', default = "Modules::default()")]
    modules: Modules,
}

#[snafu::report]
fn main() -> Result<(), Whatever> {
    let opts = argh::from_env::<Opts>();

    let (_, reader): (String, Box<dyn Read>) = {
        if let Some(input_path) = opts.input_path {
            let input_path_string = input_path.to_string_lossy().to_string();
            (
                input_path_string.clone(),
                Box::new(
                    fs::File::open(&input_path)
                        .whatever_context(format!("Failed to open file: {input_path_string}"))?,
                ),
            )
        } else {
            ("<stdin".to_owned(), Box::new(stdin()))
        }
    };

    let program = load_program_from_read(reader);
    let mut cfg = CFGBuilder::run(program);

    // For testing purposes
    if opts.modules.dump_cfg {
        print!("{cfg:?}");
        return Ok(());
    }

    // Optimizations
    // Analyses and dominance dumps print and exit, so they inspect the program
    // *before* any requested optimizations. In a real optimization pass, these
    // will not exit.
    // Dataflow analysis
    if let Some(analysis) = opts.modules.dfa {
        analysis.run(&cfg);
        return Ok(());
    }

    // Domination Pass
    if let Some(dom) = opts.modules.dom {
        dom.run(&cfg);
        return Ok(());
    }

    // LVN runs before TDCE: it leaves `id` copies and now-unused constants
    // behind, which TDCE then removes.
    // Local Value Numbering
    if opts.modules.lvn {
        LocalValueNumbering::run(&mut cfg);
    }

    // Total Dead Code Elimination
    if opts.modules.tdce {
        DeadCodeElimination::run(&mut cfg);
    }

    let optimized_program: Program = cfg.into();
    print!("{optimized_program}");

    Ok(())
}
