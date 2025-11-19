const INPUT: i32 = 36000000;

pub fn solve() {
    let part_one_solution = solve_part_one(INPUT);
    println!("Day 20, part one solution: {part_one_solution}");
    let part_two_solution = solve_part_two(INPUT);
    println!("Day 20, part two solution: {part_two_solution}");
}

fn solve_part_one(input: i32) -> i32 {
    let limit = input / 10;
    let mut houses = vec![0; limit as usize];
    for i in 1..limit {
        let mut multiplicator = 1;
        while multiplicator * i < limit {
            houses[(multiplicator * i) as usize] += i * 10;
            multiplicator += 1;
        }
    }

    for (idx, house) in houses.iter().enumerate() {
        if *house >= input {
            return idx as i32;
        }
    }
    return -1;
}

fn solve_part_two(input: i32) -> i32 {
    let limit = input / 10;
    let mut houses = vec![0; limit as usize];
    for i in 1..limit {
        for multiplicator in 1..50 {
            if multiplicator * i >= limit {
                break;
            }
            houses[(multiplicator * i) as usize] += i * 11;
        }
    }

    for (idx, house) in houses.iter().enumerate() {
        if *house >= input {
            return idx as i32;
        }
    }
    return -1;
}
