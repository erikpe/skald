pub(super) struct BlockOrder {
    pub(super) blocks: Vec<usize>,
    pub(super) unreachable_roots: Vec<usize>,
}

pub(super) fn reverse_postorder(entry: usize, successors: &[Vec<usize>]) -> BlockOrder {
    let mut seen = vec![false; successors.len()];
    let mut blocks = Vec::with_capacity(successors.len());
    append_component(entry, successors, &mut seen, &mut blocks);

    let mut unreachable_roots = Vec::new();
    while let Some(root) = seen.iter().position(|visited| !visited) {
        unreachable_roots.push(root);
        append_component(root, successors, &mut seen, &mut blocks);
    }

    BlockOrder {
        blocks,
        unreachable_roots,
    }
}

fn append_component(
    root: usize,
    successors: &[Vec<usize>],
    seen: &mut [bool],
    blocks: &mut Vec<usize>,
) {
    let mut postorder = Vec::new();
    let mut stack = vec![(root, 0)];
    seen[root] = true;

    while let Some((block, next_successor)) = stack.last_mut() {
        if let Some(&successor) = successors[*block].get(*next_successor) {
            *next_successor += 1;
            if !seen[successor] {
                seen[successor] = true;
                stack.push((successor, 0));
            }
        } else {
            postorder.push(*block);
            stack.pop();
        }
    }

    blocks.extend(postorder.into_iter().rev());
}

#[cfg(test)]
mod tests {
    use super::reverse_postorder;

    #[test]
    fn orders_reachable_then_lowest_unreachable_components_deterministically() {
        let graph = vec![
            vec![1, 2],
            vec![3],
            vec![3],
            vec![],
            vec![5],
            vec![4],
            vec![],
        ];
        let order = reverse_postorder(0, &graph);
        assert_eq!(order.blocks, vec![0, 2, 1, 3, 4, 5, 6]);
        assert_eq!(order.unreachable_roots, vec![4, 6]);
    }
}
