use std::fs;

const PATH: &str = "./input/day4.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("file is opened and read");
    let part_one_solution = solve_part_one(&input);
    println!("Day 4, part one solution: {part_one_solution}");
    let part_two_solution = solve_part_two(&input);
    println!("Day 4, part two solution: {part_two_solution}");
}

fn solve_part_one(input: &String) -> i32 {
    let mut num: i32 = 0;
    loop {
        let digest = md5::compute(format!("{}{}", input, num.to_string()));
        let hash = format!("{:x}", digest);
        if hash.starts_with("00000") {
            return num;
        }
        num += 1;
    }
}

fn solve_part_two(input: &String) -> i32 {
    let mut num: i32 = 0;
    loop {
        let digest = md5::compute(format!("{}{}", input, num.to_string()));
        let hash = format!("{:x}", digest);
        if hash.starts_with("000000") {
            return num;
        }
        num += 1;
    }
}
