use crate::solutions::fourteen::State::{FLYING, RESTING};
use std::fs;
use std::hash::Hash;
use std::str::FromStr;

const PATH: &str = "./input/day14.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("input file for day 14 is found and read");
    let part_one_solution = solve_part_one(&input, 2503);
    println!("Day 14, part one solution: {part_one_solution}");
    let part_two_solution = solve_part_two(&input, 2503);
    println!("Day 14, part two solution: {part_two_solution}");
}

fn solve_part_one(input: &String, distance: i32) -> i32 {
    let mut reindeer: Vec<Reindeer> = input
        .lines()
        .map(|line| Reindeer::from_str(line).unwrap())
        .collect();

    for _ in 0..distance {
        for r in &mut reindeer {
            r.tick();
        }
    }

    reindeer.iter().map(|r| r.distance_travelled).max().unwrap()
}

fn solve_part_two(input: &String, distance: i32) -> i32 {
    let mut reindeer: Vec<Reindeer> = input
        .lines()
        .map(|line| Reindeer::from_str(line).unwrap())
        .collect();

    for _ in 0..distance {
        for r in &mut reindeer {
            r.tick();
        }
        let max_dist = reindeer.iter().map(|r| r.distance_travelled).max().unwrap();
        for r in &mut reindeer {
            if r.distance_travelled == max_dist {
                r.score += 1;
            }
        }
    }

    reindeer.iter().map(|r| r.score).max().unwrap()
}

#[derive(PartialEq, Eq, Hash)]
struct Reindeer {
    name: String,
    speed: i32,
    flying: i32,
    rest: i32,
    state: State,
    remaining_in_state: i32,
    distance_travelled: i32,
    score: i32,
}

impl Reindeer {
    fn tick(&mut self) {
        if self.state == FLYING {
            self.distance_travelled += self.speed;
            self.remaining_in_state -= 1;
            if self.remaining_in_state == 0 {
                self.state = RESTING;
                self.remaining_in_state = self.rest;
            }
        } else {
            self.remaining_in_state -= 1;
            if self.remaining_in_state == 0 {
                self.state = FLYING;
                self.remaining_in_state = self.flying;
            }
        }
    }
}

impl FromStr for Reindeer {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();

        Ok(Reindeer {
            name: parts[0].to_string(),
            speed: i32::from_str(parts[3]).unwrap(),
            flying: i32::from_str(parts[6]).unwrap(),
            rest: i32::from_str(parts[13]).unwrap(),
            state: State::FLYING,
            remaining_in_state: i32::from_str(parts[6]).unwrap(),
            distance_travelled: 0i32,
            score: 0i32,
        })
    }
}

#[derive(PartialEq, Eq, Hash)]
enum State {
    FLYING,
    RESTING,
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "Comet can fly 14 km/s for 10 seconds, but then must rest for 127 seconds
        Dancer can fly 16 km/s for 11 seconds, but then must rest for 162 seconds";

    #[test]
    fn test_solve_part_one() {
        let actual = solve_part_one(&INPUT.to_string(), 1000);
        assert_eq!(1120, actual);
    }

    #[test]
    fn test_solve_part_two() {
        let actual = solve_part_two(&INPUT.to_string(), 1000);
        assert_eq!(689, actual);
    }
}
