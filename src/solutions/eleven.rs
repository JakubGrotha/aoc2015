use std::fs;

const PATH: &str = "./input/day11.txt";
const RADIX: u32 = 36;
const MAX_VALUE: u32 = 35;

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("input file for day 11 is opened and read");
    let parts: Vec<&str> = input.split(",").take(2).collect();
    let part_one_solution = find_password(&parts[0].to_string());
    println!("Day 11, part one solution: {part_one_solution}");
    let part_two_solution = find_password(&parts[1].to_string());
    println!("Day 11, part two solution: {part_two_solution}");
}

fn find_password(input: &String) -> String {
    let mut curr = input.clone();
    loop {
        let mut array = convert_to_array(&curr);
        let incremented_array = increment(&mut array);
        curr = convert_to_string(&incremented_array);
        if contains_straight(&curr) && !contains_forbidden(&curr) && contains_two_pairs(&curr) {
            return curr;
        }
    }
}

fn convert_to_array(input: &String) -> Vec<u32> {
    input
        .chars()
        .map(|char| char.to_digit(RADIX).unwrap())
        .collect()
}

fn convert_to_string(arr: &Vec<u32>) -> String {
    let mut output = String::new();
    arr.iter()
        .map(|element| char::from_digit(*element, RADIX).unwrap())
        .for_each(|dig| output.push(dig));

    output
}

fn increment(arr: &mut Vec<u32>) -> &Vec<u32> {
    for i in (0..arr.len()).rev() {
        let curr_val = arr[i];
        if curr_val != MAX_VALUE {
            arr[i] = curr_val + 1;
            return arr;
        } else {
            arr[i] = 10;
        }
    }
    arr
}

fn contains_straight(input: &String) -> bool {
    let mut chars = input.chars().peekable();
    let mut has_one = false;
    while let Some(curr) = &chars.next() {
        if has_one {
            if let Some(next) = chars.peek() {
                if curr.to_digit(RADIX).unwrap() == next.to_digit(RADIX).unwrap() - 1 {
                    return true;
                } else {
                    has_one = false;
                }
            }
        } else {
            if let Some(next) = chars.peek() {
                if curr.to_digit(RADIX).unwrap() == next.to_digit(RADIX).unwrap() - 1 {
                    has_one = true
                }
            }
        }
    }

    false
}

fn contains_forbidden(input: &String) -> bool {
    input.contains("i") || input.contains("o") || input.contains("l")
}

fn contains_two_pairs(input: &String) -> bool {
    let mut chars = input.chars().peekable();
    let mut taken: Vec<u8> = Vec::new();
    let mut idx = 0u8;

    while let Some(curr) = chars.next() {
        idx += 1;
        if let Some(next) = chars.peek() {
            if curr.to_digit(RADIX) == next.to_digit(RADIX) && !taken.contains(&idx) {
                taken.push(idx + 1)
            }
        }
    }

    taken.len() > 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_solve_part_one() {
        let input_to_expected = HashMap::from([("abcdefgh", "abcdffaa"), ("ghijklmn", "ghjaabcc")]);

        for (input, expected) in input_to_expected {
            let actual = find_password(&input.to_string());
            assert_eq!(expected, actual);
        }
    }

    #[test]
    fn test_increment() {
        let input_to_expected = HashMap::from([
            (vec![1, 1, 1, 1, 1, 1, 1, 1], vec![1, 1, 1, 1, 1, 1, 1, 2]),
            (vec![1, 1, 1, 1, 1, 1, 1, 35], vec![1, 1, 1, 1, 1, 1, 2, 35]),
        ]);

        for (input, expected) in input_to_expected {
            let mut input = input.clone();
            let actual = increment(&mut input);
            assert_eq!(expected, *actual);
        }
    }

    #[test]
    fn test_convert_to_array() {
        let input_to_expected =
            HashMap::from([("abc", vec![10, 11, 12]), ("xyz", vec![33, 34, 35])]);

        for (input, expected) in input_to_expected {
            let actual = convert_to_array(&input.to_string());
            assert_eq!(expected, actual);
        }
    }

    #[test]
    fn test_convert_to_string() {
        let input_to_expected =
            HashMap::from([(vec![10, 11, 12], "abc"), (vec![33, 34, 35], "xyz")]);

        for (input, expected) in input_to_expected {
            let actual = convert_to_string(&input);
            assert_eq!(expected, actual);
        }
    }

    #[test]
    fn test_contains_straight() {
        let input_to_expected = HashMap::from([
            ("abc", true),
            ("xyz", true),
            ("tetadefads", true),
            ("abcdffaa", true),
            ("dsrew", false),
            ("rrr", false),
            ("abb", false),
        ]);

        for (input, expected) in input_to_expected {
            let actual = contains_straight(&input.to_string());
            assert_eq!(expected, actual, "should be {expected} for {input}")
        }
    }

    #[test]
    fn test_contains_forbidden() {
        let input_to_expected = HashMap::from([
            ("i", true),
            ("l", true),
            ("o", true),
            ("ilo", true),
            ("abc", false),
            ("kdfhajfh", false),
            ("abcdffaa", false),
        ]);

        for (input, expected) in input_to_expected {
            let actual = contains_forbidden(&input.to_string());
            assert_eq!(expected, actual);
        }
    }

    #[test]
    fn test_contains_two_pairs() {
        let input_to_expected = HashMap::from([
            ("aabb", true),
            ("abcddabcee", true),
            ("abcdffaa", true),
            ("abc", false),
            ("udisfjfaperaa", false),
        ]);

        for (input, expected) in input_to_expected {
            let actual = contains_two_pairs(&input.to_string());
            assert_eq!(expected, actual);
        }
    }
}
