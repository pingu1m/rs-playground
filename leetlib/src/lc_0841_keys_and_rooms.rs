pub fn can_visit_all_rooms(rooms: Vec<Vec<i32>>) -> bool {
    // stack of keys
    // push keys to stack
    // while stack
    // visit key collect key
    // keep visited vec
    let mut stack = vec![];
    stack.extend(rooms[0].clone());
    let mut visited = vec![0];
    while let Some(el) = stack.pop() {
        let els = &rooms[el as usize];
        if !visited.contains(&el) {
            visited.push(el);
        }
        // println!("visiting room {el} and found keys: {els:?}");
        for key in els {
            if !visited.contains(key) {
                visited.push(*key);
                stack.push(*key);
            } else {
                // dbg!("not adding", key);
            }
        }
    }
    // dbg!(visited.clone());
    visited.len() == rooms.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex1() {
        let input = vec![vec![1], vec![2], vec![3], vec![]];
        assert_eq!(can_visit_all_rooms(input), true)
    }

    #[test]
    fn ex2() {
        let input = vec![vec![1, 3], vec![3, 0, 1], vec![2], vec![0]];
        assert_eq!(can_visit_all_rooms(input), false)
    }
}
