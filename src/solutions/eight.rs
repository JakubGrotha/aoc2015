use std::fs;

const PATH: &str = "./input/day8.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("file is found and read to string");
    let part_one_solution = solve_part_one(&input);
    println!("Day 8, part one solution: {part_one_solution}");
    let part_two_solution = solve_part_two(&input);
    println!("Day 8, part two solution: {part_two_solution}")
}

fn solve_part_one(input: &String) -> i32 {
    let total_number_of_chars = input.lines().flat_map(|line| line.chars()).count() as i32;
    let mut counter = 0i32;
    for line in input.lines() {
        let mut escape_mode = false;
        let chars: Vec<char> = line.chars().collect();
        let chars_len = chars.len();
        for (idx, char) in line.chars().enumerate() {
            if idx == 0 || idx == chars_len {
                continue;
            }
            if escape_mode {
                escape_mode = false;
                if char == 'x' {
                    counter -= 1;
                } else {
                    counter += 1;
                }
            } else {
                if char == '\\' {
                    escape_mode = true
                } else {
                    counter += 1;
                }
            }
        }
    }
    return total_number_of_chars - counter;
}

fn solve_part_two(input: &str) -> i32 {
    let total_number_of_chars_after_encoding = input
        .lines()
        .flat_map(|line| line.chars())
        .filter(|char| *char == '\\' || *char == '\"')
        .count() as i32;
    let number_of_lines = input.lines().count() as i32;

    return total_number_of_chars_after_encoding + number_of_lines * 2;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_part_one() {
        let input = "\"\"\n\"abc\"\n\"aaa\\\"aaa\"\n\"\\x27\"".to_string();
        let actual = solve_part_one(&input);
        assert_eq!(12, actual);
    }

    #[test]
    fn part_one_should_count_quotes_correctly() {
        let input = "\"\"".to_string();
        let actual = solve_part_one(&input);
        assert_eq!(2, actual);
    }

    #[test]
    fn part_one_should_count_escaped_single_char_correctly() {
        let input = "\"\\x27\"".to_string();
        let actual = solve_part_one(&input);
        assert_eq!(5, actual);
    }

    #[test]
    fn test_solve_part_two() {
        let input = "\"\"\n\"abc\"\n\"aaa\\\"aaa\"\n\"\\x27\"".to_string();
        let actual = solve_part_two(&input);
        assert_eq!(19, actual);
    }
}
