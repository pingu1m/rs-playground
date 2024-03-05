#![allow(unused)]

use std::collections::{HashMap, HashSet, VecDeque};

fn get_neighbors(graph: &[Vec<i32>], row: usize, col: usize) -> Vec<(usize, usize)> {
    let directions: Vec<(i32, i32)> = vec![(0, 1), (0, -1), (1, 0), (-1, 0)];

    let mut res = vec![];
    for (dir_row, dir_col) in directions {
        let (n_row, n_col) = (row as i32 + dir_row, col as i32 + dir_col);
        if n_row >= 0 && n_row < graph.len() as i32 && n_col >= 0 && n_col < graph[0].len() as i32 {
            // within bounds
            let ch = graph[n_row as usize][n_col as usize];
            if ch == 1 {
                res.push((n_row as usize, n_col as usize));
            }
        }
    }

    res
}

fn create_map(map: &[Vec<i32>]) -> HashMap<usize, Vec<usize>> {
    let mut res: HashMap<usize, Vec<usize>> = HashMap::new();
    for el in 0..map.len() {
        // println!("el {el}");
        for item in (el + 1)..map.len() {
            let ch = map[el][item];

            if ch == 1 {
                res.entry(el)
                    .and_modify(|mut x| x.push(item))
                    .or_insert(vec![item]);
                res.entry(item)
                    .and_modify(|mut x| x.push(el))
                    .or_insert(vec![el]);
            }
            // println!("    item: {item} ch: {ch}");
        }
    }
    res
}

pub fn find_circle_num(is_connected: Vec<Vec<i32>>) -> i32 {
    let map = create_map(&is_connected);

    fn traverse(graph: &HashMap<usize, Vec<usize>>, start: usize, mut visited: &mut Vec<usize>) {
        let mut stack = vec![start];

        while let Some(el) = stack.pop() {
            println!("visiting {el:?}");
            if !visited.contains(&el) {
                if let Some(n) = graph.get(&el) {
                    stack.extend(n.clone());
                    dbg!(n);
                }
                visited.push(el);
            }
        }
    }

    let mut visited = vec![];
    let mut components = 0;

    if map.is_empty() {
        return is_connected.len() as i32;
    }

    dbg!(map.clone());
    for el in 0..is_connected.len() {
        if !visited.contains(&el) {
            traverse(&map, el, &mut visited);
            components += 1;
        }
    }

    dbg!(components);

    components
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() {
        let input = vec![vec![1, 1, 0], vec![1, 1, 0], vec![0, 0, 1]];
        assert_eq!(find_circle_num(input), 2);
    }

    #[test]
    fn ex2() {
        let input = vec![vec![1, 0, 0], vec![0, 1, 0], vec![0, 0, 1]];
        assert_eq!(find_circle_num(input), 3);
    }

    #[test]
    fn ex3() {
        let input = vec![
            vec![1, 0, 0, 1],
            vec![0, 1, 1, 0],
            vec![0, 1, 1, 1],
            vec![1, 0, 1, 1],
        ];
        assert_eq!(find_circle_num(input), 1);
    }
}
