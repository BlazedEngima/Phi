use std::fmt::Display;

use crate::{
    graph::{Dominators, dom::BlockSetsDisplay},
    ir::{BlockId, Graph},
};

#[derive(Debug)]
pub struct DominatorTree {
    children: Vec<Vec<BlockId>>,
}

impl DominatorTree {
    #[must_use]
    pub fn compute(doms: &Dominators) -> Self {
        let mut children = vec![Vec::new(); doms.get_idoms().len()];

        for &b in doms.reverse_postorder() {
            if let Some(parent) = doms.idom(b) {
                children[parent.index()].push(b);
            }
        }

        Self { children }
    }

    #[must_use]
    pub fn children(&self, b: BlockId) -> &[BlockId] {
        &self.children[b.index()]
    }

    /// Returns a displayable representation of the dominator tree.
    ///
    /// Blocks are printed in reverse postorder, with their children
    /// listed alphabetically.
    pub fn display<'a, G: Graph>(
        &'a self,
        graph: &'a G,
        dominators: &'a Dominators,
    ) -> impl Display + 'a {
        BlockSetsDisplay {
            graph,
            blocks: dominators.reverse_postorder(),
            field: "children",
            get_members: |block| self.children(block).to_vec(),
        }
    }
}
