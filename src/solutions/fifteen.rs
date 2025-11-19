use std::fs;
use std::num::ParseIntError;
use std::str::FromStr;

const PATH: &str = "./input/day15.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("file input for day 15 is found and read");
    let part_one_solution = solve_part_one(&input);
    println!("Day 15, part one solution: {part_one_solution}");
    let part_two_solution = solve_part_two(&input);
    println!("Day 16, part two solution: {part_two_solution}");
}

fn solve_part_one(input: &String) -> i64 {
    let ingredients: Vec<Ingredient> = input
        .lines()
        .map(|line| Ingredient::from_str(line).unwrap())
        .collect();

    let mut curr = Vec::with_capacity(ingredients.len());
    let mut combinations = Vec::new();
    compute_combinations(ingredients.len(), 0, 100, &mut curr, &mut combinations);

    combinations
        .iter()
        .map(|combination| calculate_score(&ingredients, combination))
        .max()
        .unwrap()
}

fn solve_part_two(input: &String) -> i64 {
    let ingredients: Vec<Ingredient> = input
        .lines()
        .map(|line| Ingredient::from_str(line).unwrap())
        .collect();

    let mut curr = Vec::with_capacity(ingredients.len());
    let mut combinations = Vec::new();
    compute_combinations(ingredients.len(), 0, 100, &mut curr, &mut combinations);

    combinations
        .iter()
        .map(|combination| calculate_score_with_calory_requirement(&ingredients, combination, 500))
        .max()
        .unwrap()
}

fn compute_combinations(
    number_of_buckets: usize,
    pos: usize,
    remaining: i64,
    curr: &mut Vec<i64>,
    out: &mut Vec<Vec<i64>>,
) {
    if pos == number_of_buckets - 1 {
        curr[pos] = remaining;
        out.push(curr.clone());
        return;
    }

    for assigned in 0..remaining {
        curr[pos] = assigned;
        compute_combinations(number_of_buckets, pos + 1, remaining - assigned, curr, out);
    }
}

fn calculate_score(ingredients: &Vec<Ingredient>, combination: &Vec<i64>) -> i64 {
    let capacity: i64 = ingredients
        .iter()
        .zip(combination)
        .map(|it| it.0.capacity * it.1)
        .sum();

    let durability: i64 = ingredients
        .iter()
        .zip(combination)
        .map(|it| it.0.durability * it.1)
        .sum();

    let flavor: i64 = ingredients
        .iter()
        .zip(combination)
        .map(|it| it.0.flavor * it.1)
        .sum();

    let texture: i64 = ingredients
        .iter()
        .zip(combination)
        .map(|it| it.0.texture * it.1)
        .sum();

    positive_or_zero(capacity)
        * positive_or_zero(durability)
        * positive_or_zero(flavor)
        * positive_or_zero(texture)
}

fn calculate_score_with_calory_requirement(
    ingredients: &Vec<Ingredient>,
    combination: &Vec<i64>,
    wanted_calories: i64,
) -> i64 {
    let capacity: i64 = ingredients
        .iter()
        .zip(combination)
        .map(|it| it.0.capacity * it.1)
        .sum();

    let durability: i64 = ingredients
        .iter()
        .zip(combination)
        .map(|it| it.0.durability * it.1)
        .sum();

    let flavor: i64 = ingredients
        .iter()
        .zip(combination)
        .map(|it| it.0.flavor * it.1)
        .sum();

    let texture: i64 = ingredients
        .iter()
        .zip(combination)
        .map(|it| it.0.texture * it.1)
        .sum();

    let calories: i64 = ingredients
        .iter()
        .zip(combination)
        .map(|it| it.0.calories * it.1)
        .sum();

    if calories != wanted_calories {
        0i64
    } else {
        positive_or_zero(capacity)
            * positive_or_zero(durability)
            * positive_or_zero(flavor)
            * positive_or_zero(texture)
    }
}

fn positive_or_zero(num: i64) -> i64 {
    if num < 0 { 0 } else { num }
}

#[derive(Debug, PartialEq)]
struct Ingredient {
    name: String,
    capacity: i64,
    durability: i64,
    flavor: i64,
    texture: i64,
    calories: i64,
}

impl FromStr for Ingredient {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        let name = parts[0].replace(":", "");
        let capacity = i64::from_str(&parts[2].replace(",", ""))?;
        let durability = i64::from_str(&parts[4].replace(",", ""))?;
        let flavor = i64::from_str(&parts[6].replace(",", ""))?;
        let texture = i64::from_str(&parts[8].replace(",", ""))?;
        let calories = i64::from_str(parts[10])?;

        Ok(Ingredient {
            name,
            capacity,
            durability,
            flavor,
            texture,
            calories,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str =
        "Butterscotch: capacity -1, durability -2, flavor 6, texture 3, calories 8
Cinnamon: capacity 2, durability 3, flavor -2, texture -1, calories 3";

    #[test]
    fn test_solve_part_one() {
        let actual = solve_part_one(&TEST_INPUT.to_string());
        assert_eq!(62842880i64, actual);
    }

    #[test]
    fn test_solve_part_two() {
        let actual = solve_part_two(&TEST_INPUT.to_string());
        assert_eq!(57600000, actual);
    }

    #[test]
    fn test_ingredient_from_str() {
        let input = "Butterscotch: capacity -1, durability -2, flavor 6, texture 3, calories 8";
        let actual = Ingredient::from_str(input);
        assert!(actual.is_ok());
        let actual = actual.unwrap();
        let expected = Ingredient {
            name: String::from("Butterscotch"),
            capacity: -1,
            durability: -2,
            flavor: 6,
            texture: 3,
            calories: 8,
        };
        assert_eq!(expected, actual);
    }
}
