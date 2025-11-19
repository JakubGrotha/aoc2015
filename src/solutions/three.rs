use std::cmp::PartialEq;
use std::collections::{HashSet};
use std::fs;

const PATH: &str = "./input/day3.txt";

pub fn solve() {
    let day_three_input = fs::read_to_string(PATH).expect("day three input is opened and read");
    let day_one_solution = solve_part_one(&day_three_input);
    println!("Day three, part one solution: {day_one_solution}");
    let day_two_solution = solve_part_two(&day_three_input);
    println!("Day three, part two solution: {day_two_solution}");
}

fn solve_part_one(input: &String) -> i32 {
    let mut positions: HashSet<(i32, i32)> = HashSet::new();
    let mut curr = (0, 0);
    positions.insert(curr);

    for char in input.chars() {
        let next = calculate_next_position(curr, &char);
        positions.insert(next);
        curr = next;
    }
    positions.iter().count() as i32
}

fn solve_part_two(input: &String) -> i32 {
    let mut positions: HashSet<(i32, i32)> = HashSet::new();
    let mut santa_curr = (0, 0);
    let mut robot_curr = (0, 0);
    positions.insert(santa_curr);

    let mut turn = Turn::Santa;
    for char in input.chars() {
        if turn == Turn::Santa {
            let santa_next = calculate_next_position(santa_curr, &char);
            positions.insert(santa_next);
            santa_curr = santa_next;
        } else {
            let robot_next = calculate_next_position(robot_curr, &char);
            positions.insert(robot_next);
            robot_curr = robot_next;
        }
        turn = turn.next();
    }

    positions.iter().count() as i32
}

fn calculate_next_position(curr: (i32, i32), char: &char) -> (i32, i32) {
    match char {
        '>' => (curr.0 + 1, curr.1),
        '^' => (curr.0, curr.1 + 1),
        '<' => (curr.0 - 1, curr.1),
        'v' => (curr.0, curr.1 - 1),
        _ => (curr.0, curr.1),
    }
}

#[derive(PartialEq)]
enum Turn {
    Santa,
    Robot,
}

impl Turn {
    fn next(self: Self) -> Self {
        if self == Turn::Santa {
            Turn::Robot
        } else {
            Turn::Santa
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use super::*;

    #[test]
    fn test_solve_part_one() {
        let mut input_to_expected: HashMap<&str, i32> = HashMap::new();
        input_to_expected.insert(">", 2);
        input_to_expected.insert("^>v<", 4);
        input_to_expected.insert("^v^v^v^v^v", 2);

        for (k, v) in input_to_expected.into_iter() {
            let actual = solve_part_one(&k.to_string());
            assert_eq!(v, actual);
        }
    }

    #[test]
    fn test_solve_part_two() {
        let mut input_to_expected: HashMap<&str, i32> = HashMap::new();
        input_to_expected.insert("^v", 3);
        input_to_expected.insert("^>v<", 3);
        input_to_expected.insert("^v^v^v^v^v", 11);

        for (k, v) in input_to_expected.into_iter() {
            let actual = solve_part_two(&k.to_string());
            assert_eq!(v, actual);
        }
    }
}
