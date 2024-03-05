#![allow(unused)]

use std::collections::{HashMap, HashSet, VecDeque};

pub fn min_reorder2(n: i32, connections: Vec<Vec<i32>>) -> i32 {
    // create directed graph
    // create non directed graph
    // find ends
    // go from ends to 0 and check edges
    let mut d_graph: HashMap<usize, HashSet<usize>> = HashMap::new();
    let mut non_d_graph: HashMap<usize, HashSet<usize>> = HashMap::new();
    for edge in &connections {
        let (a, b) = (edge[0] as usize, edge[1] as usize);
        d_graph
            .entry(a)
            .and_modify(|mut e| {
                e.insert(b);
            })
            .or_insert(HashSet::from([b]));
        non_d_graph
            .entry(a)
            .and_modify(|mut e| {
                e.insert(b);
            })
            .or_insert(HashSet::from([b]));
        non_d_graph
            .entry(b)
            .and_modify(|mut e| {
                e.insert(a);
            })
            .or_insert(HashSet::from([a]));
    }

    fn find_ends(g: &HashMap<usize, HashSet<usize>>) -> Vec<usize> {
        g.iter()
            .filter_map(|el| {
                let (node, edges) = el;
                if edges.len() < 2 {
                    if node == &0 {
                        None
                    } else {
                        Some(node.to_owned())
                    }
                } else {
                    None
                }
            })
            .collect::<Vec<usize>>()
    }

    let ends = find_ends(&non_d_graph);

    fn count_missing_edges(
        cons: &mut Vec<Vec<i32>>,
        graph: &HashMap<usize, HashSet<usize>>,
        start: usize,
        end: usize,
    ) -> i32 {
        let mut visited = vec![start];
        let mut q = VecDeque::new();

        q.push_back((start, 0));

        while let Some(el) = q.pop_front() {
            let (el, counter) = el;
            println!("processed: {el}");
            if el == end {
                println!("GOAL: {el} -> {counter}");
                return counter;
            }
            if let Some(edges) = graph.get(&el) {
                let edges = edges
                    .iter()
                    .filter(|el| !visited.contains(el))
                    // .inspect(|el| {
                    //     println!("el {el}");
                    // })
                    .collect::<Vec<_>>();

                for edge in edges {
                    let edge = edge.to_owned();
                    if !visited.contains(&edge) {
                        visited.push(edge);
                        if !cons.contains(&vec![el as i32, edge as i32]) {
                            println!("counting edge {el} {edge}");
                            cons.push(vec![el as i32, edge as i32]);
                            q.push_back((edge, counter + 1))
                        } else {
                            q.push_back((edge, counter))
                        }
                    }
                }
            }
        }
        0
    }

    println!("directed graph {d_graph:?}");
    println!("non directed graph {non_d_graph:?}");
    println!("ends {ends:?}");
    let mut total = 0;
    let mut reference_cons = connections.to_vec();
    for end_node in ends {
        let a = count_missing_edges(&mut reference_cons, &non_d_graph, end_node, 0);
        total += a;
        println!("Missing edges from {end_node} to 0 = {a}");
    }
    total
}

pub fn min_reorder(n: i32, edges: Vec<Vec<i32>>) -> i32 {
    fn dfs(node: usize, parent: usize, edges: &Vec<Vec<(usize, bool)>>) -> i32 {
        let mut ans = 0;

        for &(neighbor, is_receding) in edges[node].iter() {
            if neighbor != parent {
                if is_receding {
                    ans += 1
                }
                ans += dfs(neighbor, node, edges);
            }
        }
        ans
    }

    let edges = {
        let mut ans = vec![Vec::new(); edges.len() + 1];
        for edge in edges {
            ans[edge[0] as usize].push((edge[1] as usize, true));
            ans[edge[1] as usize].push((edge[0] as usize, false));
        }
        ans
    };

    dfs(0, n as usize, &edges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() {
        let input = [[0, 1], [1, 3], [2, 3], [4, 0], [4, 5]]
            .map(|x| x.to_vec())
            .to_vec();
        assert_eq!(min_reorder(6, input), 3);
    }
    #[test]
    fn ex2() {
        let input = [[1, 0], [1, 2], [3, 2], [3, 4]]
            .map(|x| x.to_vec())
            .to_vec();
        assert_eq!(min_reorder(5, input), 2);
    }
    #[test]
    fn ex3() {
        let input = [[1, 0], [2, 0]].map(|x| x.to_vec()).to_vec();
        assert_eq!(min_reorder(3, input), 0);
    }
    #[test]
    fn ex4() {
        let input = [[1, 0], [1, 2], [2, 3], [4, 2]]
            .map(|x| x.to_vec())
            .to_vec();
        assert_eq!(min_reorder(5, input), 2);
    }
}
