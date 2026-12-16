use std::fmt::Display;

use indexmap::IndexSet;

use crate::{
    graph::{Dominators, dom::BlockSetsDisplay},
    ir::{BlockId, Graph},
};

#[derive(Debug)]
pub struct DominanceFrontier {
    frontiers: Vec<IndexSet<BlockId>>,
}

impl DominanceFrontier {
    pub fn compute<G: Graph>(graph: &G, doms: &Dominators) -> Self {
        let mut frontiers = vec![IndexSet::new(); graph.num_blocks()];

        for &block in doms.reverse_postorder() {
            let predecessors: IndexSet<_> = graph
                .predecessors(block)
                .filter(|&p| doms.is_reachable(p))
                .collect();

            for mut runner in predecessors {
                while Some(runner) != doms.idom(block) {
                    frontiers[runner.index()].insert(block);

                    let Some(parent) = doms.idom(runner) else {
                        break;
                    };

                    runner = parent;
                }
            }
        }

        Self { frontiers }
    }

    #[must_use]
    pub fn of(&self, b: BlockId) -> &IndexSet<BlockId> {
        &self.frontiers[b.index()]
    }

    /// Returns a displayable representation of the dominance frontiers.
    pub fn display<'a, G: Graph>(
        &'a self,
        graph: &'a G,
        dominators: &'a Dominators,
    ) -> impl Display + 'a {
        BlockSetsDisplay {
            graph,
            blocks: dominators.reverse_postorder(),
            get_members: |block| self.of(block).iter().copied().collect(),
        }
    }
}
