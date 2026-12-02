use aoc2026::input_reader;
use std::{io::BufRead, println};

fn main() {
    let reader = input_reader(file!());
    let solution = solve(reader);
    println!("{solution}");
}

fn solve(reader: impl BufRead) -> i32 {
    let mut i_color = "roygbv".chars().cycle().enumerate();
    _ = i_color.next();
    let program = reader.lines().next().unwrap().unwrap();
    let mut distance = 0;
    for c in program.chars() {
        distance = i_color.find(|(_, color)| *color == c).unwrap().0;
    }
    distance as i32
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io;
    use test_case::test_case;

    fn solve_example(input: &str) -> i32 {
        solve(io::BufReader::new(input.as_bytes()))
    }

    #[test_case("obbvb", 16)]
    #[test_case("roygbv", 11)]
    #[test_case("vbgyor", 30)]
    #[test_case("vvvvvv", 35)]
    fn test_example(example_input: &str, expected: i32) {
        assert_eq!(solve_example(example_input), expected);
    }
}
