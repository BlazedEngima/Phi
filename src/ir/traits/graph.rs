use crate::ir::BlockId;

pub trait Graph {
    fn entry(&self) -> BlockId;
    fn num_blocks(&self) -> usize;
    fn successors(&self, b: BlockId) -> impl Iterator<Item = BlockId>;
    fn predecessors(&self, b: BlockId) -> impl Iterator<Item = BlockId>;

    fn label(&self, _b: BlockId) -> Option<&str> {
        None
    }

    fn block_name(&self, b: BlockId) -> String {
        self.label(b)
            .map_or_else(|| format!("BB{b}"), str::to_owned)
    }
}
