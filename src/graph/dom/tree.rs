use crate::{
    graph::Dominators,
    ir::{BlockId, Graph},
};

pub struct DominatorTree {
    children: Vec<Vec<BlockId>>,
}

impl DominatorTree {
    pub fn compute<G: Graph>(graph: &G, doms: &Dominators) -> Self {
        let mut children = vec![Vec::new(); graph.num_blocks()];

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
}
