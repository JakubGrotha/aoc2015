use std::collections::{HashMap, HashSet};
use std::fs;

const PATH: &str = "./input/day9.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("input file for day 9 is opened and read");
    let part_one_solution = solve_part_one(&input);
    println!("Day 9, part one solution: {part_one_solution}");
    let part_two_solution = solve_part_two(&input);
    println!("Day 9, part two solution: {part_two_solution}");
}

fn solve_part_one(input: &String) -> i32 {
    let graph = generate_graph(&input);
    let mut min = i32::MAX;
    for (key, nodes) in graph.iter() {
        let curr: i32 = nodes
            .iter()
            .map(|node| compute_path_for_min(node.0, node.1, &graph, &vec![*key]))
            .min()
            .unwrap_or(i32::MAX);
        if curr < min {
            min = curr;
        }
    }
    min
}

fn solve_part_two(input: &String) -> i32 {
    let graph = generate_graph(&input);
    let mut max = i32::MIN;
    for (key, nodes) in graph.iter() {
        let curr: i32 = nodes
            .iter()
            .map(|node| compute_path_for_max(node.0, node.1, &graph, &vec![*key]))
            .max()
            .unwrap_or(i32::MAX);
        if curr > max {
            max = curr;
        }
    }
    max
}

fn compute_path_for_min(
    curr: i32,
    distance: i32,
    graph: &HashMap<i32, Vec<(i32, i32)>>,
    visited: &Vec<i32>,
) -> i32 {
    let mut cloned = visited.clone();
    cloned.push(curr);
    let nodes = graph.get(&curr).expect("key must be in the map");
    let unvisited_to_distance: Vec<(i32, i32)> = nodes
        .iter()
        .filter(|node| !cloned.contains(&node.0))
        .map(|node| node.to_owned())
        .collect();

    if unvisited_to_distance.is_empty() {
        return distance;
    } else {
        return unvisited_to_distance
            .into_iter()
            .map(|it| compute_path_for_min(it.0, distance + it.1, graph, &cloned))
            .min()
            .unwrap_or_else(|| i32::MAX);
    }
}

fn compute_path_for_max(
    curr: i32,
    distance: i32,
    graph: &HashMap<i32, Vec<(i32, i32)>>,
    visited: &Vec<i32>,
) -> i32 {
    let mut cloned = visited.clone();
    cloned.push(curr);
    let nodes = graph.get(&curr).expect("key must be in the map");
    let unvisited_to_distance: Vec<(i32, i32)> = nodes
        .iter()
        .filter(|node| !cloned.contains(&node.0))
        .map(|node| node.to_owned())
        .collect();

    if unvisited_to_distance.is_empty() {
        return distance;
    } else {
        return unvisited_to_distance
            .into_iter()
            .map(|it| compute_path_for_max(it.0, distance + it.1, graph, &cloned))
            .max()
            .unwrap_or_else(|| i32::MIN);
    }
}

fn generate_graph(input: &String) -> HashMap<i32, Vec<(i32, i32)>> {
    let mut places: HashSet<&str> = input
        .lines()
        .map(|line| line.split(" to").collect::<Vec<&str>>()[0])
        .map(str::trim)
        .collect();

    let places_to: HashSet<&str> = input
        .lines()
        .map(|line| {
            line.split(" to").collect::<Vec<&str>>()[1]
                .split("=")
                .collect::<Vec<&str>>()[0]
        })
        .map(str::trim)
        .collect();

    for place in places_to {
        places.insert(place);
    }

    let mut counter = 0i32;
    let mut place_to_idx = HashMap::new();
    for place in places {
        place_to_idx.insert(place, counter);
        counter += 1;
    }

    let mut graph: HashMap<i32, Vec<(i32, i32)>> = HashMap::new();
    for line in input.lines() {
        let to_idx = line.find(" to").expect("should have ' to'");
        let equals_idx = line.find(" =").expect("should have ' ='");

        let first_place = &line[..to_idx].trim();
        let second_place = &line[to_idx + 3..equals_idx].trim();
        let distance: i32 =
            str::parse(&line[equals_idx + 2..].trim()).expect("should be parsed to int");

        let first_place_idx = place_to_idx[first_place];
        let second_place_idx = place_to_idx[second_place];

        graph
            .entry(first_place_idx)
            .or_default()
            .push((second_place_idx, distance));
        graph
            .entry(second_place_idx)
            .or_default()
            .push((first_place_idx, distance));
    }
    graph
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_part_one() {
        let input = "London to Dublin = 464\nLondon to Belfast = 518\nDublin to Belfast = 141";
        let actual = solve_part_one(&input.to_string());
        assert_eq!(605, actual);
    }

    #[test]
    fn test_solve_part_two() {
        let input = "London to Dublin = 464\nLondon to Belfast = 518\nDublin to Belfast = 141";
        let actual = solve_part_two(&input.to_string());
        assert_eq!(982, actual);
    }
}
