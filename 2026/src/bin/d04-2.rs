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
//roygbv
const NEXT_CHAR: [char; 26] = [
    'a', 'b', 'c', 'd', 'e', 'f', 'b', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'y', 'p', 'q', 'o', 's',
    't', 'u', 'v', 'w', 'x', 'g', 'z',
];
fn next_char(c: char) -> char {
    NEXT_CHAR[c as usize - 'a' as usize]
}

fn next(candidate: String, candidate_length: usize, line: &str) -> Option<String> {
    if candidate.len() < candidate_length {
        let line_c = line.as_bytes()[candidate.len()] as char;
        if line_c != '.' {
            Some(candidate + &line_c.to_string())
        } else {
            Some(candidate + "r")
        }
    } else {
        let mut trimmed = candidate.trim_end_matches('v').to_owned();
        if trimmed.is_empty() {
            return None;
        }
        let last = trimmed.chars().last().unwrap();
        trimmed.truncate(trimmed.len() - 1);
        Some(trimmed + &next_char(last).to_string())
    }
}

fn shortest_pattern_d04_1_too_long(line: &str) -> usize {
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

fn shortest_pattern_depth_first_too_long(line: &str) -> usize {
    let re = Regex::new(line).unwrap();
    let length = line.len();
    let mut candidate_length = length;
    let mut candidate = "r".to_owned();
    if re.is_match(&repeat(&candidate, length)) {
        1
    } else {
        while let Some(next_candidate) = next(candidate, candidate_length, line) {
            if re.is_match(&repeat(&next_candidate, length)) {
                candidate_length = next_candidate.len()
            }
            candidate = next_candidate;
        }
        candidate_length
    }
}

fn check(length: usize, line: &str) -> bool {
    let mut constraints: Vec<Option<char>> = vec![None; length];
    for (i_char, char) in line.chars().enumerate() {
        if char != '.' {
            match constraints[i_char % length] {
                Some(c) if c == char => {}
                None => {
                    constraints[i_char % length] = Some(char);
                }
                Some(_) => {
                    return false;
                }
            }
        }
    }
    true
}

fn shortest_pattern(line: &str) -> usize {
    let length = line.len();
    for l in 1..length {
        if check(l, line) {
            return l;
        }
    }
    panic!();
    0
}

fn solve(reader: impl BufRead) -> i32 {
    let line = reader
        .lines()
        .map(|r| r.unwrap().replace("?", "."))
        .join("");
    shortest_pattern(&line) as i32
}

#[cfg(test)]
mod test {
    use super::*;
    use std::{assert_eq, io};

    fn solve_example(input: &str) -> i32 {
        solve(io::BufReader::new(input.as_bytes()))
    }

    #[test]
    fn test_example() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(solve_example(input), 16);
    }
}
