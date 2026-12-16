use crate::ir::BlockId;

pub trait Graph {
    fn entry(&self) -> BlockId;
    fn num_blocks(&self) -> usize;
    fn successors(&self, b: BlockId) -> impl DoubleEndedIterator<Item = BlockId>;
    fn predecessors(&self, b: BlockId) -> impl DoubleEndedIterator<Item = BlockId>;

    fn is_empty(&self) -> bool {
        self.num_blocks() == 0
    }

    fn label(&self, _b: BlockId) -> Option<&str> {
        None
    }

    fn block_name(&self, b: BlockId) -> String {
        self.label(b)
            .map_or_else(|| format!("BB{b}"), str::to_owned)
    }
}
