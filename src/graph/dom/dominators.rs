use std::fmt::Display;

use indexmap::{IndexMap, IndexSet};

use crate::{
    graph::{algorithms::reverse_postorder, dom::BlockSetsDisplay},
    ir::{BlockId, Graph},
};

#[derive(Debug)]
pub struct Dominators {
    entry: BlockId,
    doms: IndexMap<BlockId, IndexSet<BlockId>>,
    idoms: Vec<Option<BlockId>>, // None = unreachable; idom[entry] == Some(entry) internally
    rpo: Vec<BlockId>,
}

impl Dominators {
    pub fn compute<G: Graph>(graph: &G) -> Self {
        let entry = graph.entry();
        let rpo = reverse_postorder(graph);

        let idoms = Self::compute_idoms(graph, &rpo, entry);
        let doms = Self::compute_doms(&rpo, entry, &idoms);

        Self {
            entry,
            doms,
            idoms,
            rpo,
        }
    }

    /// Computes the idoms using the Cooper-Harvey-Kennedy algorithm.
    fn compute_idoms<G: Graph>(graph: &G, rpo: &[BlockId], entry: BlockId) -> Vec<Option<BlockId>> {
        // `order` maps each block to its position in reverse postorder (RPO).
        let mut order = vec![usize::MAX; graph.num_blocks()];
        for (i, &block) in rpo.iter().enumerate() {
            order[block.index()] = i;
        }

        let mut idom = vec![None; graph.num_blocks()];
        // The entry block temporarily has itself as its immediate dominator
        idom[entry.index()] = Some(entry);

        let mut changed = true;

        while changed {
            changed = false;

            for &block in rpo {
                if block == entry {
                    continue;
                }

                let mut new_idom = None;

                for pred in graph.predecessors(block) {
                    // Ignore predecessors without a known immediate dominator.
                    if idom[pred.index()].is_none() {
                        continue;
                    }

                    new_idom = Some(new_idom.map_or(pred, |current| {
                        Self::intersect(&idom, &order, pred, current)
                    }));
                }

                if new_idom != idom[block.index()] {
                    idom[block.index()] = new_idom;
                    changed = true;
                }
            }
        }

        idom[entry.index()] = None;

        idom
    }

    /// Computes full dominator sets by walking each block's idom chain.
    fn compute_doms(
        rpo: &[BlockId],
        entry: BlockId,
        idom: &[Option<BlockId>],
    ) -> IndexMap<BlockId, IndexSet<BlockId>> {
        let mut dominators = IndexMap::new();

        for &block in rpo {
            let mut doms = IndexSet::new();
            let mut current = Some(block);

            while let Some(node) = current {
                doms.insert(node);

                if node == entry {
                    break;
                }

                current = idom[node.index()];
            }

            dominators.insert(block, doms);
        }

        dominators
    }

    /// Finds the nearest common dominator of two blocks by walking up their
    /// immediate-dominator chains until they meet.
    ///
    /// Since blocks later in RPO are generally deeper in the dominator tree,
    /// it tells us which block to move upward toward its immediate dominator.
    /// This avoids having to construct or compare full dominator sets.
    fn intersect(
        idom: &[Option<BlockId>],
        order: &[usize],
        mut a: BlockId,
        mut b: BlockId,
    ) -> BlockId {
        while a != b {
            while order[a.index()] > order[b.index()] {
                a = idom[a.index()].expect("immediate dominator must exist");
            }

            while order[b.index()] > order[a.index()] {
                b = idom[b.index()].expect("immediate dominator must exist");
            }
        }

        a
    }

    #[must_use]
    pub const fn entry(&self) -> BlockId {
        self.entry
    }

    #[must_use]
    pub fn dominators(&self, b: BlockId) -> Option<&IndexSet<BlockId>> {
        self.doms.get(&b)
    }

    #[must_use]
    pub fn get_idoms(&self) -> &[Option<BlockId>] {
        &self.idoms
    }

    #[must_use]
    pub fn reverse_postorder(&self) -> &[BlockId] {
        &self.rpo
    }

    #[must_use]
    pub fn is_reachable(&self, b: BlockId) -> bool {
        self.idoms[b.index()].is_some()
    }

    /// Immediate dominator; `None` for the entry and for unreachable blocks.
    #[must_use]
    pub fn idom(&self, b: BlockId) -> Option<BlockId> {
        self.idoms[b.index()]
    }

    /// `b`, idom(b), idom(idom(b)), … up to the entry.
    pub fn dominators_of(&self, b: BlockId) -> impl Iterator<Item = BlockId> {
        std::iter::successors(self.is_reachable(b).then_some(b), |&x| self.idom(x))
    }

    #[must_use]
    pub fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        self.dominators_of(b).any(|d| d == a)
    }

    /// Returns a displayable representation of the dominator sets.
    ///
    /// Blocks are printed in reverse postorder, with their dominators
    /// listed alphabetically.
    ///
    /// # Panics
    ///
    /// Panics if a block in reverse postorder does not have a corresponding
    /// dominator set. This should never happen because reverse postorder
    /// contains only reachable blocks.
    pub fn display<'a, G: Graph>(&'a self, graph: &'a G) -> impl Display + 'a {
        BlockSetsDisplay {
            graph,
            blocks: self.reverse_postorder(),
            field: "dominators",
            get_members: |block| {
                self.dominators(block)
                    .expect("block in reverse postorder position must be reachable")
                    .iter()
                    .copied()
                    .collect()
            },
        }
    }
}
