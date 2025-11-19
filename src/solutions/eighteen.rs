use std::fs;

const PATH: &str = "./input/day18.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("input file for day 18 is found and read");
    let part_one_solution = solve_part_one(&input, 100);
    println!("Day 18, part one solution: {part_one_solution}");
    let part_two_solution = solve_part_two(&input, 100);
    println!("Day 18, part two solution: {part_two_solution}");
}

fn solve_part_one(input: &String, steps: u8) -> i32 {
    let mut curr_state = build_grid(input);
    for _ in 0..steps {
        curr_state = calculate_next(&curr_state);
    }
    count_lights_on(curr_state)
}

fn solve_part_two(input: &String, steps: u8) -> i32 {
    let mut curr_state = build_grid(input);
    let max = input.lines().count();
    curr_state[0][0] = true;
    curr_state[0][max - 1] = true;
    curr_state[max - 1][0] = true;
    curr_state[max - 1][max - 1] = true;
    for _ in 0..steps {
        curr_state = calculate_next(&curr_state);
        curr_state[0][0] = true;
        curr_state[0][max - 1] = true;
        curr_state[max - 1][0] = true;
        curr_state[max - 1][max - 1] = true;
    }
    count_lights_on(curr_state)
}

fn build_grid(input: &String) -> Vec<Vec<bool>> {
    let num_of_lines = input.lines().count();
    let mut grid = vec![vec![false; num_of_lines]; num_of_lines];
    for (x, line) in input.lines().enumerate() {
        for (y, c) in line.chars().enumerate() {
            if c == '.' {
                grid[x][y] = false
            } else {
                grid[x][y] = true
            }
        }
    }
    grid
}

fn count_lights_on(grid: Vec<Vec<bool>>) -> i32 {
    let mut counter = 0i32;
    for x in 0..grid.len() {
        for y in 0..grid.len() {
            if grid[x][y] {
                counter += 1;
            }
        }
    }
    counter
}

fn calculate_next(curr: &Vec<Vec<bool>>) -> Vec<Vec<bool>> {
    let mut updated = vec![vec![false; curr.len()]; curr.len()];
    for (x, row) in curr.iter().enumerate() {
        for (y, is_on) in row.iter().enumerate() {
            if should_be_on(curr, x, y, curr.len(), is_on) {
                updated[x][y] = true;
            } else {
                updated[x][y] = false;
            }
        }
    }
    updated
}

fn should_be_on(curr: &Vec<Vec<bool>>, x: usize, y: usize, max: usize, is_on: &bool) -> bool {
    let number_of_on_neighbours = count_on_neighbours(curr, x, y, max);
    if *is_on {
        // A light which is on stays on when 2 or 3 neighbors are on, and turns off otherwise.
        number_of_on_neighbours == 2 || number_of_on_neighbours == 3
    } else {
        // A light which is off turns on if exactly 3 neighbors are on, and stays off otherwise.
        number_of_on_neighbours == 3
    }
}

fn count_on_neighbours(curr: &Vec<Vec<bool>>, x: usize, y: usize, max: usize) -> i32 {
    let mut counter = 0i32;
    let coords = get_possible_coords(x, y, max);
    for (x, y) in coords {
        if curr[x][y] {
            counter += 1
        }
    }
    counter
}

fn get_possible_coords(x: usize, y: usize, max: usize) -> Vec<(usize, usize)> {
    let mut coords = vec![];
    if x != 0 {
        coords.push((x - 1, y));
        if y != 0 {
            coords.push((x - 1, y - 1));
        }
        if y != max - 1 {
            coords.push((x - 1, y + 1))
        }
    }
    if y != 0 {
        coords.push((x, y - 1));
        if x != max - 1 {
            coords.push((x + 1, y - 1))
        }
    }
    if x != max - 1 {
        coords.push((x + 1, y));
        if y != max - 1 {
            coords.push((x + 1, y + 1))
        }
    }
    if y != max - 1 {
        coords.push((x, y + 1))
    }

    coords
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = ".#.#.#
...##.
#....#
..#...
#.#..#
####..
";

    #[test]
    fn test_solve_part_one() {
        let actual = solve_part_one(&TEST_INPUT.to_string(), 4);
        assert_eq!(4, actual);
    }

    #[test]
    fn test_solve_part_two() {
        let actual = solve_part_two(&TEST_INPUT.to_string() , 5);
        assert_eq!(17, actual);
    }
}
