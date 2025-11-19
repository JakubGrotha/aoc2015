use std::collections::HashSet;
use std::fs;
use std::str::FromStr;

const PATH: &str = "./input/day13.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("input file for day 13 is found and read");
    let part_one_solution = solve_both_parts(&input, false);
    println!("Day 13, part one solution: {part_one_solution}");
    let part_two_solution = solve_both_parts(&input, true);
    println!("Day 13, part two solution: {part_two_solution}");
}

fn solve_both_parts(input: &String, adds_me: bool) -> i32 {
    let entries: Vec<Entry> = input
        .lines()
        .map(|line| Entry::from_str(line))
        .filter(|entry| entry.is_ok())
        .map(|entry| entry.unwrap())
        .collect();

    let mut people: HashSet<String> = entries
        .iter()
        .map(|entry| vec![entry.first_person.clone(), entry.second_person.clone()])
        .flatten()
        .collect();

    if adds_me {
        people.insert("me".to_string());
    }

    let permutations = generate_all_possible_permutations(vec![], &people);

    permutations
        .iter()
        .map(|permutation| calculate_satisfaction(permutation, &entries))
        .max()
        .unwrap()
}

fn generate_all_possible_permutations(
    curr: Vec<String>,
    people: &HashSet<String>,
) -> Vec<Vec<String>> {
    if people.len() == 1 {
        let mut curr = curr.clone();
        curr.push(people.iter().last().unwrap().clone());
        return vec![curr];
    }

    let mut all: Vec<Vec<String>> = Vec::new();
    for person in people {
        let mut people = people.clone();
        people.remove(person);
        let mut curr = curr.clone();
        curr.push(person.clone());

        let perms = generate_all_possible_permutations(curr, &people);
        for perm in perms {
            all.push(perm);
        }
    }

    all
}

fn calculate_satisfaction(case: &Vec<String>, entries: &Vec<Entry>) -> i32 {
    let mut total = 0i32;

    for entry in entries {
        let first_person_idx = find_idx(case, &entry.first_person);
        let second_person_idx = find_idx(case, &entry.second_person);

        let sit_next = determine_sit_next(first_person_idx, second_person_idx, case.len());

        if sit_next {
            match entry.change {
                Change::INCREASE => total += entry.value,
                Change::DECREASE => total -= entry.value,
            }
        }
    }

    total
}

fn find_idx(case: &Vec<String>, person: &String) -> usize {
    for idx in 0..case.len() {
        if case[idx] == *person {
            return idx;
        }
    }
    panic!("person not found!");
}

fn determine_sit_next(first: usize, second: usize, len: usize) -> bool {
    (first + 1) % len == second || (second + 1) % len == first
}

struct Entry {
    first_person: String,
    second_person: String,
    change: Change,
    value: i32,
}

impl FromStr for Entry {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(" ").collect();
        let first_person = parts[0].to_string();
        let mut second_person = parts[parts.len() - 1].to_string();
        second_person.remove(second_person.len() - 1);

        let value = parts
            .iter()
            .map(|it| i32::from_str(it))
            .find(|it| it.is_ok())
            .expect("numeric value should be found")
            .unwrap();

        let entry = Entry {
            first_person,
            second_person,
            change: Change::from_str(s)?,
            value,
        };
        Ok(entry)
    }
}

enum Change {
    INCREASE,
    DECREASE,
}

impl FromStr for Change {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("gain") {
            return Ok(Change::INCREASE);
        } else if s.contains("lose") {
            return Ok(Change::DECREASE);
        }
        return Err("change could not be detected");
    }
}

#[cfg(test)]
mod tests {
    use crate::solutions::thirteen::solve_both_parts;

    #[test]
    fn test_solve_part_one() {
        let input = "Alice would gain 54 happiness units by sitting next to Bob.
Alice would lose 79 happiness units by sitting next to Carol.
Alice would lose 2 happiness units by sitting next to David.
Bob would gain 83 happiness units by sitting next to Alice.
Bob would lose 7 happiness units by sitting next to Carol.
Bob would lose 63 happiness units by sitting next to David.
Carol would lose 62 happiness units by sitting next to Alice.
Carol would gain 60 happiness units by sitting next to Bob.
Carol would gain 55 happiness units by sitting next to David.
David would gain 46 happiness units by sitting next to Alice.
David would lose 7 happiness units by sitting next to Bob.
David would gain 41 happiness units by sitting next to Carol.";
        let actual = solve_both_parts(&input.to_string(), false);
        assert_eq!(330, actual);
    }
}
