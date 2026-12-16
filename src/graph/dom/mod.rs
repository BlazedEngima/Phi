mod dominators;
mod format;
mod frontier;
mod tree;

pub use dominators::Dominators;
use format::BlockSetsDisplay;
pub use frontier::DominanceFrontier;
pub use tree::DominatorTree;

use crate::ir::ProgramCFG;

#[derive(Debug, Clone, Copy)]
pub enum DomPass {
    Dominators,
    DominatorTree,
    DominanceFrontier,
}

impl DomPass {
    pub fn run(&self, cfg: &ProgramCFG) {
        for graph in cfg.get_functions() {
            match self {
                Self::Dominators => {
                    let dominators = Dominators::compute(graph);
                    println!("{}", dominators.display(graph));
                }
                Self::DominatorTree => {
                    let dominators = Dominators::compute(graph);
                    let tree = DominatorTree::compute(&dominators);

                    println!("{}", tree.display(graph, &dominators));
                }
                Self::DominanceFrontier => {
                    let dominators = Dominators::compute(graph);
                    let frontier = DominanceFrontier::compute(graph, &dominators);

                    println!("{}", frontier.display(graph, &dominators));
                }
            }
        }
    }
}
