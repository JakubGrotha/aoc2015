use regex::Regex;
use std::collections::{HashSet};
use std::fs;

const PATH: &str = "./input/day5.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("input file for day 5 is open and read");
    let part_one_solution = solve_part_one(&input);
    println!("{part_one_solution}");
    let part_two_solution = solve_part_two(&input);
    println!("{part_two_solution}");
}

fn solve_part_one(input: &String) -> i32 {
    input
        .lines()
        .filter(|line| contains_at_least_three_vowels(line))
        .filter(|line| contains_letter_that_appears_twice_in_a_row(line))
        .filter(|line| does_not_contain_forbidden(line))
        .count() as i32
}

fn solve_part_two(input: &String) -> i32 {
    input
        .lines()
        .filter(|line| contains_pair_of_letters_condition(line))
        .filter(|line| contains_letter_in_between_condition(line))
        .count() as i32
}

fn contains_at_least_three_vowels(input: &str) -> bool {
    let vowel_count = input
        .chars()
        .filter(|char| *char == 'a' || *char == 'e' || *char == 'i' || *char == 'o' || *char == 'u')
        .count();
    vowel_count >= 3
}

fn contains_letter_that_appears_twice_in_a_row(input: &str) -> bool {
    let chars: HashSet<char> = input.chars().collect();
    for char in chars {
        let needle = format! {"{}{}", char, char};
        if input.contains(needle.as_str()) {
            return true;
        }
    }
    false
}

fn does_not_contain_forbidden(input: &str) -> bool {
    !(input.contains("ab") || input.contains("cd") || input.contains("pq") || input.contains("xy"))
}

fn contains_pair_of_letters_condition(input: &str) -> bool {
    let mut pairs = HashSet::new();
    let mut previous: &str = "";
    let mut offset = 0;
    loop {
        if offset == input.len() - 1 {
            break;
        }
        let curr = &input[offset..offset + 2];
        if curr == previous {
            previous = "";
            offset += 1;
            continue;
        }
        if pairs.contains(curr) {
            return true;
        }
        pairs.insert(curr);
        previous = curr;
        offset += 1;
    }
    false
}

fn contains_letter_in_between_condition(input: &str) -> bool {
    let chars: HashSet<char> = input.chars().collect();
    for char in chars {
        let pattern = Regex::new(&format!("{}[a-z]{}", char, char)).unwrap();
        if pattern.is_match(input) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_solve_part_one() {
        let mut input_to_expected = HashMap::new();
        input_to_expected.insert("ugknbfddgicrmopn", 1);
        input_to_expected.insert("aaa", 1);
        input_to_expected.insert("jchzalrnumimnmhp", 0);
        input_to_expected.insert("haegwjzuvuyypxyu", 0);
        input_to_expected.insert("dvszwmarrgswjxmb", 0);

        for (input, expected) in input_to_expected.into_iter() {
            let actual = solve_part_one(&String::from(input));
            assert_eq!(expected, actual);
        }
    }

    #[test]
    fn test_solve_part_two() {
        let mut input_to_expected = HashMap::new();
        input_to_expected.insert("qjhvhtzxzqqjkmpb", 1);
        input_to_expected.insert("xxyxx", 1);
        input_to_expected.insert("uurcxstgmygtbstg", 0);
        input_to_expected.insert("ieodomkazucvgmuy", 0);

        for (input, expected) in input_to_expected.into_iter() {
            let actual = solve_part_two(&String::from(input));
            assert_eq!(expected, actual);
        }
    }
}
