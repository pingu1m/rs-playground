#![allow(unused)]

use std::cell::RefCell;
use std::cmp::Ordering;
use std::ops::Deref;
use std::rc::Rc;

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}
impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }

    pub fn pretty_print_tree2(root: Option<Rc<RefCell<TreeNode>>>) {
        fn display_tree(node: &Option<Rc<RefCell<TreeNode>>>, prefix: &str, is_left: bool) {
            if let Some(n) = node {
                let borrowed = n.borrow();

                let node_type = if is_left { "├──" } else { "└──" };

                println!("{}{}{}", prefix, node_type, borrowed.val);

                let new_prefix = if is_left {
                    format!("{}│   ", prefix)
                } else {
                    format!("{}    ", prefix)
                };

                display_tree(&borrowed.left, &new_prefix, true);
                display_tree(&borrowed.right, &new_prefix, false);
            }
        }

        display_tree(&root, "", false);
    }

    pub fn from_string(vals: String) -> Node {
        let mut vals = vals
            .split(',')
            .map(|x| {
                if x == "null" {
                    None
                } else {
                    x.parse::<i64>().ok()
                }
            })
            .collect::<Vec<_>>();

        fn helper(values: &[Option<i64>], i: usize) -> Node {
            if values.is_empty() {
                return None;
            }
            if i >= values.len() {
                return None;
            }

            let first = &values[i];

            if let Some(value) = first {
                let left = helper(values, 2 * i + 1);
                let right = helper(values, 2 * i + 2);

                Some(Rc::new(RefCell::new(TreeNode {
                    val: *value as i32,
                    left,
                    right,
                })))
            } else {
                None
            }
        }
        let root = helper(&vals, 0);

        let _a = Some(Rc::new(RefCell::new(TreeNode {
            val: 1,
            left: None,
            right: None,
        })));

        root
    }
}
struct Solution;

fn node(n: TreeNode) -> Node {
    Some(Rc::new(RefCell::new(n)))
}

type Node = Option<Rc<RefCell<TreeNode>>>;
use std::collections::{HashMap, VecDeque};
impl Solution {
    pub fn delete_node(root: Node, val: i32) -> Node {
        fn mini(mut root: Node) -> Node {
            let mut temp = None;
            while root.as_ref().is_some() {
                temp = root.clone();
                root = root.unwrap().borrow_mut().left.clone();
            }
            temp.clone()
        }
        fn solve(node: Node, v: i32) -> Node {
            match node {
                Some(mut n) => {
                    if n.borrow().val == v {
                        let mut b = n.borrow_mut();
                        if b.left.as_ref().is_none() && b.right.as_ref().is_none() {
                            return None;
                        } else if b.left.as_ref().is_some() && b.right.as_ref().is_none() {
                            return b.left.take();
                        } else if b.left.as_ref().is_none() && b.right.as_ref().is_some() {
                            return b.right.take();
                        } else {
                            let mini = mini(b.right.clone()).unwrap();
                            let mini = mini.borrow().val;
                            b.val = mini;
                            b.right = solve(b.right.clone(), mini);
                        }
                    } else if n.borrow().val > v {
                        let mut b = n.borrow_mut();
                        b.left = solve(b.left.clone(), v);
                    } else {
                        let mut b = n.borrow_mut();
                        b.right = solve(b.right.clone(), v);
                    }
                    Some(n)
                }
                None => None,
            }
        }
        solve(root, val)
    }
    pub fn find_min(root: &Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        if let Some(root_node) = root {
            let mut current = root_node.clone();
            while let Some(left) = &current.clone().borrow().left {
                current = left.clone()
            }
            Some(current.clone())
        } else {
            None
        }
    }

    pub fn delete_node2(
        root: Option<Rc<RefCell<TreeNode>>>,
        key: i32,
    ) -> Option<Rc<RefCell<TreeNode>>> {
        match &root {
            None => return None,
            Some(node) => {
                let borrowed_node = &mut node.borrow_mut();
                match borrowed_node.val.cmp(&key) {
                    Ordering::Less => {
                        borrowed_node.right = Solution::delete_node(borrowed_node.right.take(), key)
                    }
                    Ordering::Greater => {
                        borrowed_node.left = Solution::delete_node(borrowed_node.left.take(), key)
                    }
                    Ordering::Equal => match (&borrowed_node.left, &borrowed_node.right) {
                        (None, None) => return None,
                        (Some(_), None) => return borrowed_node.left.clone(),
                        (None, Some(_)) => return borrowed_node.right.clone(),
                        (Some(_), Some(_)) => {
                            let min = Solution::find_min(&borrowed_node.right.clone());
                            let min_val = min.clone().unwrap().borrow().val;
                            borrowed_node.val = min_val;
                            borrowed_node.right =
                                Solution::delete_node(borrowed_node.right.take(), min_val)
                        }
                    },
                }
            }
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() {
        let input = TreeNode::from_string("5,3,6,2,4,null,7".to_string());
        let res = TreeNode::from_string("5,4,6,2,null,null,7".to_string());
        TreeNode::pretty_print_tree2(input.clone());
        let response = Solution::delete_node(input.clone(), 3);
        TreeNode::pretty_print_tree2(response.clone());

        assert_eq!(Solution::delete_node(input, 3), res);
    }

    #[test]
    fn ex2() {
        let input = TreeNode::from_string("5,3,6,2,4,null,7".to_string());
        let res = TreeNode::from_string("5,3,6,2,4,null,7".to_string());
        assert_eq!(Solution::delete_node(input, 0), res);
    }
}
