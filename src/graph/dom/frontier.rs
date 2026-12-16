use std::fmt::Display;

use indexmap::IndexSet;

use crate::{
    graph::{Dominators, dom::BlockSetsDisplay},
    ir::{BlockId, Graph},
};

#[derive(Debug)]
pub struct DominanceFrontier {
    sets: Vec<IndexSet<BlockId>>,
}

impl DominanceFrontier {
    pub fn compute<G: Graph>(graph: &G, doms: &Dominators) -> Self {
        let mut sets = vec![IndexSet::new(); graph.num_blocks()];

        for &b in doms.reverse_postorder() {
            let predecessors: Vec<_> = graph
                .predecessors(b)
                .filter(|&p| doms.is_reachable(p))
                .collect();

            if predecessors.len() < 2 {
                continue;
            }

            let stop = doms.idom(b);
            for p in predecessors {
                let mut runner = p;

                while Some(runner) != stop {
                    sets[runner.index()].insert(b);

                    match doms.idom(runner) {
                        Some(r) => runner = r,
                        None => break,
                    }
                }
            }
        }

        Self { sets }
    }

    #[must_use]
    pub fn of(&self, b: BlockId) -> &IndexSet<BlockId> {
        &self.sets[b.index()]
    }

    /// Returns a displayable representation of the dominance frontiers.
    ///
    /// Blocks are printed in reverse postorder, with their frontier
    /// members listed alphabetically.
    pub fn display<'a, G: Graph>(
        &'a self,
        graph: &'a G,
        dominators: &'a Dominators,
    ) -> impl Display + 'a {
        BlockSetsDisplay {
            graph,
            blocks: dominators.reverse_postorder(),
            field: "frontier",
            get_members: |block| self.of(block).iter().copied().collect(),
        }
    }
}
