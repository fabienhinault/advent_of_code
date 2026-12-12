use aoc2026::input_reader;
use itertools::Itertools;
use regex::{self, Regex};
use std::{
    assert_eq,
    collections::{HashMap, HashSet},
    fs,
    io::{self, BufRead, Write},
    iter::once,
    println, vec,
};

fn main() {
    let reader = input_reader(file!());
    let solution = solve(reader);
    println!("{solution:?}");
}

fn capture_from(line: &str) -> Option<&str> {
    let re_from = Regex::new(r#"^[A-Z]* is .* from ([A-Z]*)$"#).unwrap();
    re_from
        .captures(line)
        .iter()
        .next()
        .map(|cs| cs.get(1).unwrap().as_str())
}

fn capture_between(line: &str) -> Option<(&str, &str)> {
    let re_between = Regex::new(r#"^[A-Z]* is between ([A-Z]*) and ([A-Z]*)$"#).unwrap();
    let capture_between = re_between.captures(line);
    capture_between
        .iter()
        .next()
        .map(|cs| (cs.get(1).unwrap().as_str(), cs.get(2).unwrap().as_str()))
}

fn solve(reader: impl BufRead) {
    let re_all = Regex::new(r#"^([A-Z]*) is.*$"#).unwrap();
    let lines = reader.lines().map(|r| r.unwrap()).collect_vec();
    let mut previous_length = lines.len();
    let mut filtered = filter_lines(re_all.clone(), lines);
    while previous_length != filtered.len() {
        previous_length = filtered.len();
        filtered = filter_lines(re_all.clone(), filtered);
    }
    dbg!(&filtered);

    let output_path = "input/".to_owned()
        + file!()
            .to_owned()
            .split("-")
            .next()
            .unwrap()
            .to_owned()
            .split("/")
            .last()
            .unwrap()
        + "_clean";
    let mut writer = std::io::BufWriter::new(std::fs::File::create(output_path).unwrap());
    writer.write_all(filtered.iter().join("\n").as_bytes());
}

fn filter_lines(re_all: Regex, lines: Vec<String>) -> Vec<String> {
    let locations: HashSet<String> = lines
        .iter()
        .map(|l| {
            re_all
                .captures(l)
                .iter()
                .next()
                .unwrap()
                .get(1)
                .unwrap()
                .as_str()
                .to_owned()
        })
        .collect();
    dbg!(&locations);
    let filtered = lines
        .iter()
        .filter(|l| match capture_between(l) {
            Some((c1, c2)) => locations.contains(c1) && locations.contains(c2),
            None => match capture_from(l) {
                Some(c) => locations.contains(c),
                None => true,
            },
        })
        .cloned()
        .collect_vec();
    filtered
}

#[cfg(test)]
mod test {
    use super::*;
    use std::{assert_eq, io};
    use test_case::test_case;

    fn solve_example(input: &str) {
        solve(io::BufReader::new(input.as_bytes()));
    }

    #[test]
    fn test_example() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        solve_example(input);
    }

    #[test_case("B is +17,-161 from A", Some("A"))]
    #[test_case("C is -91,+60 from D", Some("D"))]
    #[test_case("G is +0,-0 from H", Some("H"))]
    #[test_case("A is at 10606,13707", None)]
    #[test_case("SHOVEL is between F and C", None)]
    fn test_capture_from(line: &str, expected_capture: Option<&str>) {
        assert_eq!(capture_from(line), expected_capture);
    }

    #[test_case("SHOVEL is between F and C", Some(("F", "C")))]
    #[test_case("D is between E and B", Some(("E", "B")))]
    #[test_case("A is at 10606,13707", None)]
    #[test_case("G is +0,-0 from H", None)]
    fn test_capture_between(line: &str, expected_captures: Option<(&str, &str)>) {
        assert_eq!(capture_between(line), expected_captures);
    }

    #[test]
    fn test_div() {
        assert_eq!(-1 / 1, -1);
    }

    #[test]
    fn test_scope() {
        fn a() -> i32 {
            0
        }
        fn c() -> i32 {
            0
        }
        {
            fn b() -> i32 {
                a()
            }
            fn a() -> i32 {
                1
            }
            assert_eq!(b(), 1);
        }
        {
            fn b() -> i32 {
                c()
            }
            assert_eq!(b(), 0);
        }
    }
}
