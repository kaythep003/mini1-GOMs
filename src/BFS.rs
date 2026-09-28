use std::collections::{HashMap, HashSet, VecDeque};

/// Performs a Breadth-First Search traversal on an unweighted graph.
fn bfs(graph: &HashMap<u32, Vec<u32>>, start: u32) -> Vec<u32> {
    let mut order = Vec::new();
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    // Initialize the search with the starting node
    visited.insert(start);
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        order.push(current);

        // Get neighbors of the current node
        if let Some(neighbors) = graph.get(&current) {
            for &neighbor in neighbors {
                // If the neighbor hasn't been visited, mark it and queue it
                if visited.insert(neighbor) {
                    queue.push_back(neighbor);
                }
            }
        }
    }

    order
}