use serde_json::{Map, Value};
use std::fs;

const PATH: &str = "./input/day12.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("input file for day 12 is found and read");
    let root: Value = serde_json::from_str(&input).expect("json input is parsed correctly");
    let part_one_solution = count_part_one(&root);
    println!("Day 12, part one solution: {part_one_solution}");
    let part_two_solution = count_part_two(&root);
    println!("Day 12, part two solution: {part_two_solution}");
}

fn count_part_one(node: &Value) -> i64 {
    match node {
        Value::Number(num) => num.as_i64().unwrap(),
        Value::Array(values) => values.into_iter().map(|v| count_part_one(v)).sum(),
        Value::Object(map) => map.into_iter().map(|(_, v)| count_part_one(v)).sum(),
        _ => 0,
    }
}

fn count_part_two(node: &Value) -> i64 {
    match node {
        Value::Number(num) => num.as_i64().unwrap(),
        Value::Array(values) => values.into_iter().map(|v| count_part_two(v)).sum(),
        Value::Object(map) if contains_red(&map) => 0,
        Value::Object(map) => map.into_iter().map(|(_, v)| count_part_two(v)).sum(),
        _ => 0,
    }
}

fn contains_red(map: &Map<String, Value>) -> bool {
    map.values()
        .filter(|it| it.is_string())
        .map(|it| it.to_string())
        .any(|it| it == "\"red\"")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_solve_part_two() {
        let input_to_expected = HashMap::from([("[1,{\"c\":\"red\",\"b\":2},3]", 4)]);

        for (input, expected) in input_to_expected {
            let node: Value = serde_json::from_str(input).unwrap();
            let actual = count_part_two(&node);
            assert_eq!(expected, actual);
        }
    }
}
