use std::fs;
use std::str::FromStr;

const PATH: &str = "./input/day16.txt";

const CHILDREN: i32 = 3;
const CATS: i32 = 7;
const SAMOYEDS: i32 = 2;
const POMERANIANS: i32 = 3;
const AKITAS: i32 = 0;
const VIZSLAS: i32 = 0;
const GOLDFISH: i32 = 5;
const TREES: i32 = 3;
const CARS: i32 = 2;
const PERFUMES: i32 = 1;

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("Input file for day 16 is found and read");
    let part_one_solution = solve_both(&input, check_one);
    println!("Day 16, part one solution: {part_one_solution}");
    let part_two_solution = solve_both(&input, check_two);
    println!("Day 16, part two solution: {part_two_solution}");
}

fn solve_both(input: &String, check_fn: fn(&Aunt) -> bool) -> i32 {
    let aunts: Vec<Aunt> = input
        .lines()
        .map(|line| Aunt::from_str(line).unwrap())
        .collect();

    aunts
        .iter()
        .enumerate()
        .filter(|(_, a)| check_fn(a))
        .map(|(idx, _)| idx)
        .last()
        .unwrap() as i32
        + 1
}

fn check_one(aunt: &Aunt) -> bool {
    aunt.children.map(|it| it == CHILDREN).unwrap_or(true)
        && aunt.cats.map(|it| it == CATS).unwrap_or(true)
        && aunt.samoyeds.map(|it| it == SAMOYEDS).unwrap_or(true)
        && aunt.pomeranians.map(|it| it == POMERANIANS).unwrap_or(true)
        && aunt.akitas.map(|it| it == AKITAS).unwrap_or(true)
        && aunt.vizslas.map(|it| it == VIZSLAS).unwrap_or(true)
        && aunt.goldfish.map(|it| it == GOLDFISH).unwrap_or(true)
        && aunt.trees.map(|it| it == TREES).unwrap_or(true)
        && aunt.cars.map(|it| it == CARS).unwrap_or(true)
        && aunt.perfumes.map(|it| it == PERFUMES).unwrap_or(true)
}

fn check_two(aunt: &Aunt) -> bool {
    aunt.children.map(|it| it == CHILDREN).unwrap_or(true)
        && aunt.cats.map(|it| it > CATS).unwrap_or(true)
        && aunt.samoyeds.map(|it| it == SAMOYEDS).unwrap_or(true)
        && aunt.pomeranians.map(|it| it < POMERANIANS).unwrap_or(true)
        && aunt.akitas.map(|it| it == AKITAS).unwrap_or(true)
        && aunt.vizslas.map(|it| it == VIZSLAS).unwrap_or(true)
        && aunt.goldfish.map(|it| it < GOLDFISH).unwrap_or(true)
        && aunt.trees.map(|it| it > TREES).unwrap_or(true)
        && aunt.cars.map(|it| it == CARS).unwrap_or(true)
        && aunt.perfumes.map(|it| it == PERFUMES).unwrap_or(true)
}

struct Aunt {
    children: Option<i32>,
    cats: Option<i32>,
    samoyeds: Option<i32>,
    pomeranians: Option<i32>,
    akitas: Option<i32>,
    vizslas: Option<i32>,
    goldfish: Option<i32>,
    trees: Option<i32>,
    cars: Option<i32>,
    perfumes: Option<i32>,
}

impl FromStr for Aunt {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Aunt {
            children: find_in_str(s, "children"),
            cats: find_in_str(s, "cats"),
            samoyeds: find_in_str(s, "samoyeds"),
            pomeranians: find_in_str(s, "pomeranians"),
            akitas: find_in_str(s, "akitas"),
            vizslas: find_in_str(s, "vizslas"),
            goldfish: find_in_str(s, "goldfish"),
            trees: find_in_str(s, "trees"),
            cars: find_in_str(s, "cars"),
            perfumes: find_in_str(s, "perfumes"),
        })
    }
}

fn find_in_str(s: &str, key: &str) -> Option<i32> {
    let idx = s.find(key)?;
    let start = idx + key.len() + 2;
    let end = if start + 2 == s.len() + 1 {
        start + 1
    } else {
        start + 2
    };
    let val = &s[start..end].replace(",", "");
    let val = i32::from_str(val).unwrap();

    Some(val)
}
