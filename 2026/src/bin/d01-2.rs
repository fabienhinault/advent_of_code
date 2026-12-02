use aoc2026::input_reader;
use itertools::Itertools;
use std::{
    collections::HashMap,
    fs,
    io::{self, BufRead},
    println,
};

fn main() {
    let reader = input_reader(file!());
    let solution = solve(reader);
    println!("{solution}");
}

fn solve(reader: impl BufRead) -> i32 {
    let map = reader
        .lines()
        .map(|r| r.unwrap())
        .map(|s| s.parse::<i32>().unwrap())
        .fold(HashMap::<i32, usize>::new(), |mut acc, elt| {
            acc.entry(elt).and_modify(|v| *v += 1).or_insert(1);
            acc
        });
    let mut ids = map.into_iter().collect_vec();
    ids.sort_by_key(|(_, count)| *count);
    ids[0].0 * ids[1].0 * ids[2].0
}

#[cfg(test)]
mod test {
    use super::*;

    fn solve_example(input: &str) -> i32 {
        solve(io::BufReader::new(input.as_bytes()))
    }

    #[test]
    fn test_example() {
        let example_input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(solve_example(example_input), 193050);
    }
}
