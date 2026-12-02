use aoc2026::input_reader;
use std::{collections::HashMap, io::BufRead, println};

fn main() {
    let reader = input_reader(file!());
    let solution = solve(reader);
    println!("{solution}");
}

fn distance_from(char: char, start: char) -> usize {
    const COLORS: &[u8] = "roygbvroygbv".as_bytes();
    let start_pos = COLORS.iter().position(|c| *c == start as u8).unwrap();
    COLORS[(start_pos + 1)..]
        .iter()
        .position(|c| *c == char as u8)
        .unwrap()
        + 1
}

fn char_max_distance(chars: &HashMap<char, usize>, start: char) -> char {
    *chars
        .keys()
        .max_by_key(|c| distance_from(**c, start))
        .unwrap()
}

fn solve(reader: impl BufRead) -> i32 {
    let program = reader.lines().next().unwrap().unwrap();
    let mut chars = program
        .chars()
        .fold(HashMap::<char, usize>::new(), |mut acc, elt| {
            *acc.entry(elt).or_insert(0) += 1;
            acc
        });
    let mut distance = 0;
    let mut start = 'r';
    while !chars.is_empty() {
        let char = char_max_distance(&chars, start);
        distance += distance_from(char, start);
        start = char;
        *chars.get_mut(&char).unwrap() -= 1;
        if *chars.get(&char).unwrap() == 0 {
            chars.remove(&char);
        }
    }
    distance as i32
}

#[cfg(test)]
mod test {
    use super::*;
    use std::{assert_eq, io};
    use test_case::test_case;

    fn solve_example(input: &str) -> i32 {
        solve(io::BufReader::new(input.as_bytes()))
    }

    #[test_case('r', 'r', 6)]
    #[test_case('r', 'y', 2)]
    #[test_case('r', 'b', 4)]
    #[test_case('b', 'b', 6)]
    #[test_case('b', 'y', 4)]
    #[test_case('y', 'y', 6)]
    fn test_distance(start: char, char: char, expected: usize) {
        assert_eq!(distance_from(char, start), expected);
    }

    #[test_case("rrbbyy", 32)]
    #[test_case("rvvvbg", 33)]
    #[test_case("groovyyoyo", 55)]
    #[test_case("roygbvroygbvroygbv", 103)]
    fn test_example(example_input: &str, expected: i32) {
        assert_eq!(solve_example(example_input), expected);
    }
}
