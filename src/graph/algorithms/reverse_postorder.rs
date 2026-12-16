use crate::ir::{BlockId, Graph};

use super::traversal::postorder;

/// Computes reverse postorder of the reachable graph.
///
/// RPO is obtained by reversing DFS postorder.
pub fn reverse_postorder<G: Graph>(graph: &G) -> Vec<BlockId> {
    let mut order = postorder(graph);
    order.reverse();
    order
}
