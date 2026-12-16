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

        for (idx, parent) in doms.get_idoms().iter().enumerate() {
            if let Some(parent) = parent {
                let child = BlockId(idx);
                children[parent.index()].push(child);
            }
        }

        Self { children }
    }

    #[must_use]
    pub fn children(&self, b: BlockId) -> &[BlockId] {
        &self.children[b.index()]
    }
}
