use aoc2026::input_reader;
use itertools::Itertools;
use regex::{self, Regex};
use std::{collections::HashMap, io::BufRead, println};

fn main() {
    let reader = input_reader(file!());
    let solution = solve(reader);
    println!("{solution}");
}

fn repeat(pattern: &str, length: usize) -> String {
    let mut s = pattern.to_owned().repeat(length);
    s.split_off(length);
    s
}

fn increase(candidates: Vec<String>, c: char) -> Vec<String> {
    if c == '.' {
        candidates
            .into_iter()
            .cartesian_product("roygbv".chars())
            .map(|(candidate, c)| candidate + &c.to_string())
            .collect_vec()
    } else {
        candidates
            .into_iter()
            .map(|candidate| candidate + &c.to_string())
            .collect_vec()
    }
}

fn shortest_pattern(line: &str) -> usize {
    let re = Regex::new(line).unwrap();
    let length = line.len();
    let mut candidates = vec!["".to_owned()];
    for c in line.chars() {
        candidates = increase(candidates, c);
        if let Some(winner) = candidates
            .iter()
            .find(|candidate| re.is_match(&repeat(candidate, length)))
        {
            return winner.len();
        }
    }
    panic!();
    0
}

fn solve(reader: impl BufRead) -> i32 {
    let lines = reader
        .lines()
        .map(|r| r.unwrap().replace("?", "."))
        .collect_vec();
    let mut count = 0;
    for line in lines.into_iter() {
        count += shortest_pattern(&line);
    }
    count as i32
}

#[cfg(test)]
mod test {
    use super::*;
    use std::{assert_eq, io};
    use test_case::test_case;

    fn solve_example(input: &str) -> i32 {
        solve(io::BufReader::new(input.as_bytes()))
    }

    #[test]
    fn test_example() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(solve_example(input), 16);
    }
}
