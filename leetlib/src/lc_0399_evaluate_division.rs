#![allow(unused)]

use std::collections::{HashMap, HashSet, VecDeque};

pub fn calc_equation(
    equations: Vec<Vec<String>>,
    values: Vec<f64>,
    queries: Vec<Vec<String>>,
) -> Vec<f64> {
    /*
    You are given an array of variable pairs equations and an array of real numbers values,
    where equations[i] = [Ai, Bi] and values[i]
    represent the equation Ai / Bi = values[i].

    Each Ai or Bi is a string that represents a single variable.

    You are also given some queries, where queries[j] = [Cj, Dj] represents the jth query where you must find the answer for Cj / Dj = ?.
    Return the answers to all queries. If a single answer cannot be determined, return -1.0.

    Note: The input is always valid. No dividing by zero
    Note: The variables that do not occur in the list of equations are undefined, so the answer cannot be determined for them.
    */

    let mut map: HashMap<&str, HashMap<&str, f64>> = HashMap::new();
    let mut vars: HashSet<String> = HashSet::new();

    for (i, eq) in equations.iter().enumerate() {
        let (a, b) = (eq[0].as_str(), eq[1].as_str());
        let div_res = values[i];
        let a_val = div_res;
        let b_val = 1.0 / div_res;
        // println!("{a}/{b} -> {a_val:?}");
        // println!("{b}/{a} -> {b_val:?}");

        vars.insert(a.to_string());
        vars.insert(b.to_string());
        // build equation map and work out all possible
        // HashMap<&str, HashMap<&str, f64>>
        map.entry(a)
            .and_modify(|e| {
                e.insert(b, a_val);
            })
            .or_insert(HashMap::from([(b, a_val)]));
        map.entry(b)
            .and_modify(|e| {
                e.insert(a, b_val);
            })
            .or_insert(HashMap::from([(a, b_val)]));
    }

    // dbg!(&map);

    fn get_steps(map: &HashMap<&str, HashMap<&str, f64>>, a: &str, b: &str) -> Vec<String> {
        let mut queue: VecDeque<(String, Vec<String>)> = VecDeque::new();
        queue.push_back((a.to_string(), vec![a.to_string()]));

        while let Some(els) = queue.pop_front() {
            let (n, mut visited) = els;
            if n == b {
                return visited;
            }
            if let Some(options) = map.get(n.as_str()) {
                for node in options.keys() {
                    let node = node.to_string();
                    if !visited.contains(&node) {
                        let mut n_visited = visited.clone();
                        n_visited.push(node.clone());
                        queue.push_back((node, n_visited))
                    }
                }
            }
        }

        vec![]
    }

    fn reduce_steps(
        map: &HashMap<&str, HashMap<&str, f64>>,
        steps: Vec<String>,
        a: &str,
        b: &str,
    ) -> f64 {
        fn round(n: f64) -> f64 {
            let a = n * 100000.0;
            let b = a.floor();
            let c = b / 100000.0;
            // println!("n: {n}, {a}, {b}, {c}");
            // n
            c
        }
        let vals = &steps
            .windows(2)
            .map(|e| {
                let r = map.get(e[0].as_str()).unwrap().get(e[1].as_str()).unwrap();
                r.to_owned()
            })
            .collect::<Vec<_>>();

        let res: f64 = vals.iter().product();

        // println!("vals: {vals:?}, res: {res}");
        round(res)
    }

    let mut results = vec![];

    for q in queries {
        let (a, b) = (q[0].as_str(), q[1].as_str());
        if vars.contains(a) && vars.contains(b) {
            if a != b {
                let res = get_steps(&map, a, b);

                if res.is_empty() {
                    results.push(-1.0);
                } else {
                    // println!("steps: {res:?}");
                    let f = reduce_steps(&map, res.clone(), a, b);
                    // println!("query: {q:?} -> {f}");
                    results.push(f);
                }
            } else {
                results.push(1.0);
            }
        } else {
            results.push(-1.0);
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() {
        let equations = [["a", "b"], ["b", "c"]]
            .iter()
            .map(|e| e.iter().map(|ee| ee.to_string()).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let values = [2.0, 3.0].to_vec();
        let queries = [["a", "c"], ["b", "a"], ["a", "e"], ["a", "a"], ["x", "x"]]
            .iter()
            .map(|e| e.iter().map(|ee| ee.to_string()).collect::<Vec<_>>())
            .collect::<Vec<_>>();

        assert_eq!(
            calc_equation(equations, values, queries),
            [6.00000, 0.50000, -1.00000, 1.00000, -1.00000].to_vec()
        )
    }
    #[test]
    fn ex2() {
        let equations = [["a", "b"], ["b", "c"], ["bc", "cd"]]
            .iter()
            .map(|e| e.iter().map(|ee| ee.to_string()).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let values = [1.5, 2.5, 5.0].to_vec();
        let queries = [["a", "c"], ["c", "b"], ["bc", "cd"], ["cd", "bc"]]
            .iter()
            .map(|e| e.iter().map(|ee| ee.to_string()).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let output = [3.75000, 0.40000, 5.00000, 0.20000].to_vec();

        assert_eq!(calc_equation(equations, values, queries), output)
    }
    #[test]
    fn ex3() {
        let equations = [["a", "b"]]
            .iter()
            .map(|e| e.iter().map(|ee| ee.to_string()).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let values = [0.5].to_vec();
        let queries = [["a", "b"], ["b", "a"], ["a", "c"], ["x", "y"]]
            .iter()
            .map(|e| e.iter().map(|ee| ee.to_string()).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let output = [0.50000, 2.00000, -1.00000, -1.00000].to_vec();

        assert_eq!(calc_equation(equations, values, queries), output)
    }

    #[test]
    fn ex4() {
        let equations = [["x1", "x2"], ["x2", "x3"], ["x3", "x4"], ["x4", "x5"]]
            .iter()
            .map(|e| e.iter().map(|ee| ee.to_string()).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let values = [3.0, 4.0, 5.0, 6.0].to_vec();
        let queries = [
            ["x1", "x5"],
            ["x5", "x2"],
            ["x2", "x4"],
            ["x2", "x2"],
            ["x2", "x9"],
            ["x9", "x9"],
        ]
        .iter()
        .map(|e| e.iter().map(|ee| ee.to_string()).collect::<Vec<_>>())
        .collect::<Vec<_>>();
        let output = [0.50000, 2.00000, -1.00000, -1.00000].to_vec();

        assert_eq!(calc_equation(equations, values, queries), output)
    }
}
