use crate::solutions::six::Action::*;
use std::fs;

const PATH: &str = "./input/day6.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("file is opened and read to string");
    let part_one_solution = solve_part_one(&input);
    println!("Day 6, part one solution: {part_one_solution}");
    let part_two_solution = solve_part_two(&input);
    println!("Day 6, part two solution: {part_two_solution}");
}

fn solve_part_one(input: &String) -> i32 {
    let mut array = vec![vec![false; 1000]; 1000];

    for line in input.lines() {
        let action = Action::find_in_line(line);
        let Coordinates {
            start_x,
            stop_x,
            start_y,
            stop_y,
        } = find_coordinates(line, &action);

        for x in start_x..=stop_x {
            for y in start_y..=stop_y {
                match action {
                    TurnOn => array[x][y] = true,
                    TurnOff => array[x][y] = false,
                    Toggle => {
                        let curr = array[x][y];
                        if curr {
                            array[x][y] = false
                        } else {
                            array[x][y] = true
                        }
                    }
                }
            }
        }
    }
    let mut counter = 0;
    for x in 0..1000 {
        for y in 0..1000 {
            if array[x][y] {
                counter += 1
            }
        }
    }
    counter
}

fn solve_part_two(input: &String) -> i32 {
    let mut array = vec![vec![0; 1000]; 1000];

    for line in input.lines() {
        let action = Action::find_in_line(line);
        let Coordinates {
            start_x,
            stop_x,
            start_y,
            stop_y,
        } = find_coordinates(line, &action);

        for x in start_x..=stop_x {
            for y in start_y..=stop_y {
                let curr = array[x][y];
                match action {
                    TurnOn => array[x][y] = curr + 1,
                    TurnOff => array[x][y] = if curr == 0 { 0 } else { curr - 1 },
                    Toggle => array[x][y] = curr + 2,
                }
            }
        }
    }

    let mut counter = 0;
    for x in 0..1000 {
        for y in 0..1000 {
            counter += array[x][y];
        }
    }
    counter
}

fn find_coordinates(line: &str, action: &Action) -> Coordinates {
    let first_comma_idx = line.find(",").expect("there has to be at least one comma");
    let last_comma_idx = line.rfind(",").expect("there has to be at least one comma");
    if first_comma_idx == last_comma_idx {
        panic!("comma indexes should be different");
    }
    let through_idx = line.find(" through").expect("there has to be 'through'");
    let action_len = (action.length()) as usize;

    let start_x: usize =
        str::parse(&line[action_len..first_comma_idx]).expect("should parse start x");
    let start_y: usize =
        str::parse(&line[first_comma_idx + 1..through_idx]).expect("should parse start y");
    let stop_x: usize =
        str::parse(&line[through_idx + 9..last_comma_idx]).expect("should parse stop x");
    let stop_y: usize = str::parse(&line[last_comma_idx + 1..]).expect("should parse stop y");
    Coordinates {
        start_x,
        stop_x,
        start_y,
        stop_y,
    }
}

enum Action {
    TurnOn,
    TurnOff,
    Toggle,
}

impl Action {
    fn find_in_line(input: &str) -> Action {
        if input.starts_with("turn on") {
            return TurnOn;
        } else if input.starts_with("turn off") {
            return TurnOff;
        } else if input.starts_with("toggle") {
            return Toggle;
        }
        panic!("unknown action")
    }

    fn length(self: &Self) -> i32 {
        match self {
            TurnOn => 8,
            TurnOff => 9,
            Toggle => 7,
        }
    }
}

struct Coordinates {
    start_x: usize,
    stop_x: usize,
    start_y: usize,
    stop_y: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_solve_part_one() {
        let mut input_to_expected = HashMap::new();
        input_to_expected.insert("turn on 0,0 through 999,999", 1_000_000);
        input_to_expected.insert("toggle 0,0 through 999,0", 1_000);
        input_to_expected.insert("turn off 499,499 through 500,500", 0);

        for (input, expected) in input_to_expected {
            let actual = solve_part_one(&input.to_string());
            assert_eq!(expected, actual);
        }
    }
}
