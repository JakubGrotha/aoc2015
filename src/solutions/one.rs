use std::fs;

const PATH: &str = "./input/day1.txt";

pub fn solve() {
    let day_one_input = fs::read_to_string(PATH).expect("input file for day 1 is open and parsed");
    part_one(&day_one_input);
    part_two(&day_one_input);
}

fn part_one(input: &String) {
    let increasing_count = input.chars().filter(|char| *char == '(').count();
    let decreasing_count = input.chars().filter(|char| *char == ')').count();
    let result = increasing_count - decreasing_count;
    println!("{result}")
}

fn part_two(input: &String) {
    let mut current_level = 0;
    let mut result_idx = 0;
    let chars: Vec<char> = input.chars().collect();
    for (i, char) in chars.iter().enumerate() {
        if *char == '(' {
            current_level += 1;
        } else {
            current_level -= 1;
            if current_level < 0 {
                result_idx = i + 1;
                break;
            }
        }
    }
    println!("{result_idx}");
}
