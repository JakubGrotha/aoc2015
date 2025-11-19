use std::fs;

const PATH: &str = "./input/day2.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("input file should be opened and read");
    let lines: Vec<&str> = input.lines().filter(|line| !line.is_empty()).collect();

    let part_one_solution = solve_part_one(&lines);
    println!("part one solution: {part_one_solution}");
    let part_two_solution = solve_part_two(&lines);
    println!("part two solution: {part_two_solution}")
}

fn solve_part_one(lines: &Vec<&str>) -> i32 {
    let mut result = 0;
    for line in lines {
        let lengths = get_lengths(line);

        let area_one = lengths.get(0).unwrap() * lengths.get(1).unwrap();
        let area_two = lengths.get(0).unwrap() * lengths.get(2).unwrap();
        let area_three = lengths.get(1).unwrap() * lengths.get(2).unwrap();

        let areas = vec![area_one, area_two, area_three];
        let smallest = areas.iter().min().unwrap();

        let total = 2 * area_one + 2 * area_two + 2 * area_three + smallest;
        result += total;
    }
    result
}

fn solve_part_two(lines: &Vec<&str>) -> i32 {
    let mut result = 0;
    for line in lines {
        let lengths = get_lengths(line);
        let length_one = lengths.get(0).unwrap();
        let length_two = lengths.get(1).unwrap();
        let length_three = lengths.get(2).unwrap();
        let volume = length_one * length_two * length_three;
        let perimeter_one = 2 * length_one + 2 * length_two;
        let perimeter_two = 2 * length_one + 2 * length_three;
        let perimeter_three = 2 * length_two + 2 * length_three;
        let perimeters = vec![perimeter_one, perimeter_two, perimeter_three];
        let total = perimeters.iter().min().unwrap() + volume;
        result += total;
    }
    result
}

fn get_lengths(line: &str) -> Vec<i32> {
    let lengths: Vec<i32> = line
        .split("x")
        .map(|it| str::parse(it).expect("value is parsed to integer"))
        .collect();

    if lengths.len() != 3 {
        panic!("should have 3 lengths!")
    }

    lengths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_part_one() {
        let lines = vec!["2x3x4", "1x1x10"];
        let result = solve_part_one(&lines);
        assert_eq!(58 + 43, result)
    }

    #[test]
    fn test_solve_part_two() {
        let lines = vec!["2x3x4", "1x1x10"];
        let result = solve_part_two(&lines);
        assert_eq!(34 + 14, result);
    }
}
