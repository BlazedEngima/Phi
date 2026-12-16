mod dominators;
mod format;
mod frontier;
mod tree;

pub use dominators::Dominators;
use format::BlockSetsDisplay;
pub use frontier::DominanceFrontier;
pub use tree::DominatorTree;

use crate::ir::{Graph, ProgramCFG};

pub struct DomPass;

impl DomPass {
    pub fn run(cfg: &ProgramCFG) {
        for func in cfg.get_functions() {
            Self::execute(func);
        }
    }

    fn execute<G: Graph>(graph: &G) {
        let dominators = Dominators::compute(graph);
        let tree = DominatorTree::compute(&dominators);
        let frontier = DominanceFrontier::compute(graph, &dominators);

        println!("Dominators:");
        print!("{}", dominators.display(graph));

        println!("\nDominator Tree:");
        print!("{}", tree.display(graph, &dominators));

        println!("\nDominance Frontier:");
        print!("{}", frontier.display(graph, &dominators));
    }
}
