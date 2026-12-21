use crate::ir::BlockId;

/// The minimal view of a CFG that structural algorithms need.
///
/// Traversals and dominators are generic over this trait so they do not
/// depend on `FunctionCFG` internals. Block ids must be dense in
/// `0..num_blocks()`: algorithms index side tables directly by `BlockId`.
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

    fn name(&self, b: BlockId) -> String {
        self.label(b)
            .map_or_else(|| format!("BB{b}"), str::to_owned)
    }
}
