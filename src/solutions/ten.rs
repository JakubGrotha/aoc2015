use std::fs;
use std::str::FromStr;

const PATH: &str = "./input/day10.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("input file for day 10 is opened and read");
    let part_one_solution = solve_both_parts(&input, 40);
    println!("Day 10, part one solution: {part_one_solution}");
    let part_two_solution = solve_both_parts(&input, 50);
    println!("Day 11, part two solution: {part_two_solution}")
}

fn solve_both_parts(input: &String, number_of_times: i32) -> i32 {
    let mut curr_input = input.clone();
    for _ in 0..number_of_times {
        let mut curr_char: char = curr_input.chars().take(1).last().unwrap();
        let mut curr_char_counter = 1;
        let mut output = String::from("");
        for char in curr_input.chars().into_iter().skip(1) {
            if char == curr_char {
                curr_char_counter += 1;
            } else {
                output.push(char::from_str(&curr_char_counter.to_string()).unwrap());
                output.push(curr_char);
                curr_char_counter = 1;
                curr_char = char;
            }
        }
        output.push(char::from_str(&curr_char_counter.to_string()).unwrap());
        output.push(curr_char);
        curr_input = output;
    }
    curr_input.len() as i32
}

#[cfg(test)]
mod test {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_solve_part_one() {
        let input_to_expected = HashMap::from([
            (("1", 1), 2),
            (("1", 2), 2),
            (("1", 3), 4),
            (("1", 4), 6),
            (("1", 5), 6),
        ]);

        for (input, expected) in input_to_expected.into_iter() {
            let actual = solve_both_parts(&input.0.to_string(), input.1);
            assert_eq!(expected, actual)
        }
    }
}
