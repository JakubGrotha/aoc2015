use std::collections::HashMap;
use std::fs;
use std::str::FromStr;

const PATH: &str = "./input/day17.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("Input file for day 17 is found and read");
    let numbers: Vec<u8> = input
        .lines()
        .map(|line| u8::from_str(line).unwrap())
        .collect();
    let part_one_solution = solve_part_one(&numbers, 150);
    println!("Day 17, part one solution: {part_one_solution}");
    let part_two_solution = solve_part_two(&numbers, 150);
    println!("Day 17, part two solution: {part_two_solution}");
}

fn solve_part_one(containers: &Vec<u8>, target: u8) -> i32 {
    let mut result = 0i32;
    for (i, _) in containers.iter().enumerate() {
        result += try_fill(i, 0, containers, target);
    }
    result
}

fn try_fill(curr_idx: usize, sum: i32, containers: &Vec<u8>, target: u8) -> i32 {
    if curr_idx > containers.len() - 1 {
        return 0;
    }
    let curr_sum = sum + containers[curr_idx] as i32;
    if curr_sum == target as i32 {
        return 1;
    }
    if curr_sum > target as i32 {
        return 0;
    }
    let mut result = 0i32;
    for i in curr_idx + 1..containers.len() {
        result += try_fill(i, curr_sum, containers, target);
    }
    result
}

fn solve_part_two(containers: &Vec<u8>, target: u8) -> i32 {
    let mut buckets_to_num = HashMap::new();
    for (i, _) in containers.iter().enumerate() {
        try_fill_two(i, 0, containers, target, 1, &mut buckets_to_num);
    }
    let min = buckets_to_num.keys().min().unwrap();
    buckets_to_num[min]
}

fn try_fill_two(
    curr_idx: usize,
    sum: i32,
    containers: &Vec<u8>,
    target: u8,
    counter: i32,
    tracker: &mut HashMap<i32, i32>,
) {
    if curr_idx > containers.len() - 1 {
        return;
    }
    let curr_sum = sum + containers[curr_idx] as i32;
    if curr_sum == target as i32 {
        let curr = tracker.entry(counter).or_insert(0);
        *curr += 1;
        return;
    }
    if curr_sum > target as i32 {
        return;
    }
    for i in curr_idx + 1..containers.len() {
        try_fill_two(i, curr_sum, containers, target, counter + 1, tracker);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_part_one() {
        let input = vec![20, 15, 10, 5, 5];
        let actual = solve_part_one(&input, 25);
        assert_eq!(4, actual);
    }

    #[test]
    fn test_solve_part_two() {
        let input = vec![20, 15, 10, 5, 5];
        let actual = solve_part_two(&input, 25);
        assert_eq!(3, actual);
    }
}
