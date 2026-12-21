use std::collections::HashSet;

use crate::ir::{BlockId, Graph};

/// Standard DFS algorithm
#[allow(unused)]
pub fn preorder<G: Graph>(graph: &G) -> Vec<BlockId> {
    let mut visited = HashSet::new();
    let mut res = Vec::with_capacity(graph.num_blocks());

    if graph.is_empty() {
        return res;
    }

    let mut stack = vec![graph.entry()];

    while let Some(block) = stack.pop() {
        if !visited.insert(block) {
            continue;
        }

        res.push(block);

        for successor in graph.successors(block).rev() {
            if !visited.contains(&successor) {
                stack.push(successor);
            }
        }
    }

    res
}

/// DFS in postorder
///
/// Iterative rather than recursive so deep CFGs cannot overflow the call
/// stack. Successors are pushed in reverse so they are visited in source
/// order, which keeps reverse postorder (and therefore dominator output
/// order) deterministic.
pub fn postorder<G: Graph>(graph: &G) -> Vec<BlockId> {
    let mut visited = HashSet::new();
    let mut res = Vec::with_capacity(graph.num_blocks());

    if graph.is_empty() {
        return res;
    }

    // `true` means that node has been expanded (children has been added to stack)
    // and can be pushed into the result.
    let mut stack = vec![(graph.entry(), false)];

    while let Some((block, expanded)) = stack.pop() {
        if expanded {
            res.push(block);
            continue;
        }

        if !visited.insert(block) {
            continue;
        }

        // Process the node after its successors.
        stack.push((block, true));

        for successor in graph.successors(block).rev() {
            if !visited.contains(&successor) {
                stack.push((successor, false));
            }
        }
    }

    res
}

/// Returns all blocks reachable from the graph entry.
#[allow(unused)]
pub fn reachable<G: Graph>(graph: &G) -> HashSet<BlockId> {
    preorder(graph).into_iter().collect()
}
