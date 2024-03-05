#![allow(unused)]

use std::collections::VecDeque;

pub fn nearest_exit(maze: Vec<Vec<char>>, entrance: Vec<i32>) -> i32 {
    fn bfs(grid: &[Vec<char>], start: &[i32]) {
        let mut q = VecDeque::new();
        q.push_back(start.to_vec());

        let mut visited: Vec<Vec<i32>> = vec![];

        while let Some(el) = q.pop_front() {
            let (i, j) = (el[0], el[1]);
        }
    }

    2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() {
        let maze = [
            ["+", "+", ".", "+"],
            [".", ".", ".", "+"],
            ["+", "+", "+", "."],
        ]
        .iter()
        .map(|row| {
            row.map(|el| el.parse::<char>().unwrap())
                .into_iter()
                .collect::<Vec<char>>()
        })
        .collect::<Vec<_>>();
        let entrance = [1, 2].to_vec();
        let expected = 1;
        assert_eq!(nearest_exit(maze, entrance), expected)
    }

    #[test]
    fn ex2() {
        let maze = [["+", "+", "+"], [".", ".", "."], ["+", "+", "+"]]
            .iter()
            .map(|row| {
                row.map(|el| el.parse::<char>().unwrap())
                    .into_iter()
                    .collect::<Vec<char>>()
            })
            .collect::<Vec<_>>();
        let entrance = [1, 0].to_vec();
        let expected = 2;
        assert_eq!(nearest_exit(maze, entrance), expected)
    }

    #[test]
    fn ex3() {
        let maze = [[".", "+"]]
            .iter()
            .map(|row| {
                row.map(|el| el.parse::<char>().unwrap())
                    .into_iter()
                    .collect::<Vec<char>>()
            })
            .collect::<Vec<_>>();
        let entrance = [0, 0].to_vec();
        let expected = -1;
        assert_eq!(nearest_exit(maze, entrance), expected)
    }
}
