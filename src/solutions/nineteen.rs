use std::collections::{HashMap, HashSet};
use std::fs;

const PATH: &str = "./input/day19.txt";

pub fn solve() {
    let input = fs::read_to_string(PATH).expect("input file for day 19 is found and read");
    let replacements = get_replacements(&input);
    let molecule = get_molecule(&input);
    let part_one_solution = solve_part_one(&replacements, molecule);
    println!("Day 19, part one solution: {part_one_solution}");
}

fn solve_part_one(replacements: &HashMap<&str, Vec<&str>>, molecule: &str) -> i32 {
    let mut result = HashSet::new();
    for (idx, c) in molecule.chars().enumerate() {
        let c = c.to_string();
        let c = c.as_str();
        if let Some(replacement_vec) = replacements.get(c) {
            for replacement in replacement_vec {
                let new = (&molecule[..idx]).to_owned() + replacement + &molecule[idx + 1..];
                result.insert(new);
            }
        }
    }
    for i in 0..molecule.len() - 1 {
        let slice = &molecule[i..i + 2];
        if let Some(replacement_vec) = replacements.get(slice) {
            for replacement in replacement_vec {
                let new = (&molecule[..i]).to_owned() + replacement + &molecule[i + 2..];
                result.insert(new);
            }
        }
    }
    result.len() as i32
}

fn get_replacements(input: &String) -> HashMap<&str, Vec<&str>> {
    let mut replacements = HashMap::new();
    for line in input.lines() {
        if line.contains("=>") {
            let parts: Vec<&str> = line.split(" => ").collect();
            let entry = replacements.entry(parts[0]).or_insert(vec![]);
            entry.push(parts[1]);
        }
    }

    replacements
}

fn get_molecule(input: &String) -> &str {
    input.lines().last().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "H => HO
H => OH
O => HH

HOH
";

    #[test]
    fn test_solve_part_one() {
        let molecule_to_expected = HashMap::from([("HOH", 4), ("HOHOHO", 7)]);
        let replacements = HashMap::from([("H", vec!["HO", "OH"]), ("O", vec!["HH"])]);
        for (molecule, expected) in molecule_to_expected {
            let actual = solve_part_one(&replacements, molecule);
            assert_eq!(expected, actual);
        }
    }

    // #[test]
    // fn test_solve_part_two() {
    //     let molecule_to_expected = HashMap::from([("HOH", 3), ("HOHOH", 6)]);
    //     let replacements = HashMap::from([
    //         ("e", vec!["H", "O"]),
    //         ("H", vec!["HO", "OH"]),
    //         ("O", vec!["HH"]),
    //     ]);
    //     for (molecule, expected) in molecule_to_expected {
    //         let actual = solve_part_two(&replacements, molecule);
    //         assert_eq!(expected, actual);
    //     }
    // }

    #[test]
    fn test_get_replacements() {
        let input = INPUT.to_string();
        let actual = get_replacements(&input);
        let expected = HashMap::from([("H", vec!["HO", "OH"]), ("O", vec!["HH"])]);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_get_molecule() {
        let input = INPUT.to_string();
        let actual = get_molecule(&input);
        assert_eq!("HOH", actual);
    }
}
