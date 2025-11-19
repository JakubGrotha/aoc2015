use std::collections::HashMap;
use std::fs;

const PATH: &str = "./input/day7.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("file is opened and read");
    let part_one_solution = solve_both_parts(&input, &mut HashMap::new(), false);
    println!("Day 7, part one solution: {part_one_solution}");
    let mut map = HashMap::from([("b".to_string(), part_one_solution)]);
    let part_two_solution = solve_both_parts(&input, &mut map, true);
    println!("Day 7, part two solution: {part_two_solution}")
}

fn solve_both_parts(input: &String, map: &mut HashMap<String, u16>, is_pt_two: bool) -> u16 {
    let mut changed = true;
    while changed {
        changed = false;
        for line in input.lines() {
            if is_pt_two && line.ends_with(" -> b") {
                continue;
            }
            let parts: Vec<&str> = line.splitn(2, " -> ").collect();
            let command = Command::try_resolve(parts.get(0).unwrap());
            let receiver = parts.get(1).unwrap().trim().to_string();
            let before = map.len();

            match command {
                Command::ASSIGN(value) => {
                    let value: Option<u16> = match value.parse() {
                        Ok(it) => Some(it),
                        Err(_) => map.get(&value).copied(),
                    };
                    match value {
                        Some(val) => {
                            map.insert(receiver, val);
                        }
                        None => (),
                    }
                }
                Command::AND(left, right) => {
                    let (left, right) = find_left_and_right_value(left, right, &map);
                    if left == None || right == None {
                        continue;
                    }
                    let result = left.unwrap() & right.unwrap();
                    map.insert(receiver, result);
                }
                Command::OR(left, right) => {
                    let (left, right) = find_left_and_right_value(left, right, &map);
                    if left == None || right == None {
                        continue;
                    }
                    let result = left.unwrap() | right.unwrap();
                    map.insert(receiver, result);
                }
                Command::LSHIFT(left, right) => {
                    let (left, right) = find_left_and_right_value(left, right, &map);
                    if left == None || right == None {
                        continue;
                    }
                    let result = left.unwrap() << right.unwrap();
                    map.insert(receiver, result);
                }
                Command::RSHIFT(left, right) => {
                    let (left, right) = find_left_and_right_value(left, right, &map);
                    if left == None || right == None {
                        continue;
                    }
                    let result = left.unwrap() >> right.unwrap();
                    map.insert(receiver, result);
                }
                Command::NOT(it) => {
                    let value = match it.parse() {
                        Ok(it) => Some(it),
                        Err(_) => match map.get(&it) {
                            Some(it) => Some(*it),
                            None => None,
                        },
                    };
                    if value == None {
                        continue;
                    }
                    let result = !value.unwrap();
                    map.insert(receiver, result);
                }
            }
            if map.len() > before {
                changed = true;
            }
        }
    }
    *map.get(&'a'.to_string()).unwrap()
}

enum Command {
    ASSIGN(String),
    AND(String, String),
    OR(String, String),
    LSHIFT(String, String),
    RSHIFT(String, String),
    NOT(String),
}

impl Command {
    fn try_resolve(slice: &str) -> Self {
        if slice.contains("AND") {
            let (left, right) = get_parts(slice, " AND ");
            Command::AND(left, right)
        } else if slice.contains("OR") {
            let (left, right) = get_parts(slice, " OR ");
            Command::OR(left, right)
        } else if slice.contains("LSHIFT") {
            let (left, right) = get_parts(slice, " LSHIFT ");
            Command::LSHIFT(left, right)
        } else if slice.contains("RSHIFT") {
            let (left, right) = get_parts(slice, " RSHIFT ");
            Command::RSHIFT(left, right)
        } else if slice.contains("NOT") {
            Command::NOT(slice[4..].to_string())
        } else {
            Command::ASSIGN(slice.trim().to_string())
        }
    }
}

fn get_parts(slice: &str, pattern: &str) -> (String, String) {
    let parts: Vec<&str> = slice.splitn(2, pattern).collect();
    let left: String = str::parse(parts.get(0).unwrap()).expect("left value is parsed correctly");
    let right: String = str::parse(parts.get(1).unwrap()).expect("right value is parsed correctly");
    (String::from(left.trim()), String::from(right.trim()))
}

fn find_left_and_right_value(
    left: String,
    right: String,
    map: &HashMap<String, u16>,
) -> (Option<u16>, Option<u16>) {
    let left_value = match left.parse() {
        Ok(it) => Some(it),
        Err(_) => match map.get(&left) {
            Some(it) => Some(*it),
            None => None,
        },
    };
    let right_value = match right.parse() {
        Ok(it) => Some(it),
        Err(_) => match map.get(&right) {
            Some(it) => Some(*it),
            None => None,
        },
    };

    (left_value, right_value)
}
