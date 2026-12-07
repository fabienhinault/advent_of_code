use aoc2026::input_reader;
use itertools::Itertools;
use regex::{self, Regex};
use std::{
    collections::{HashMap, HashSet},
    io::BufRead,
    iter::once,
    println, vec,
};

macro_rules! before {
    ($A:ident is at $x:literal,$y:literal) => {};
    ($B:ident is $x:literal,$y:literal from $A:ident) => {
        let $A: fn() -> [i32; 2] = || [0, 0];
    };
    ($D:ident is between $E:ident and $B:ident) => {
        let $E: fn() -> [i32; 2] = || [0, 0];
        let $B: fn() -> [i32; 2] = || [0, 0];
    };
}

macro_rules! line {
    ($A:ident is at $x:literal,$y:literal) => {
        let $A: fn() -> [i32; 2] = || [$x, $y];
    };
    ($B:ident is $x:literal,$y:literal from $A:ident) => {
        let $B = || {
            let [x_from, y_from] = $A();
            [$x + x_from, y_from + $y]
        };
    };
    ($D:ident is between $E:ident and $B:ident) => {
        let $D = || {
            let [x_e, y_e] = $E();
            let [x_b, y_b] = $B();
            [(x_b + x_e) / 2, (y_b + y_e) / 2]
        };
    };
}

fn main() {
    before!(A is at 10606,13707);
    before!(B is 17,-161 from A);
    before!(C is -91,60 from D);
    before!(E is at 10379,13888);
    before!(G is 0,-0 from H);
    before!(SHOVEL is between F and C);
    before!(F is at 9960,13817);
    before!(D is between E and B);

    line!(A is at 10606,13707);
    line!(B is 17,-161 from A);
    line!(C is -91,60 from D);
    line!(E is at 10379,13888);
    line!(G is 0,-0 from H);
    line!(SHOVEL is between F and C);
    line!(F is at 9960,13817);
    line!(D is between E and B);

    line!(SHOVEL is between F and C);

    println!("{:?}", SHOVEL());
}

fn solve(reader: impl BufRead) -> i32 {
    0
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
    fn test_line() {
        assert_eq!(SHOVEL!(), [10185, 13797]);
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
        assert_eq!(solve_example(input), 6);
    }

    #[test_case("[9] [bksp]", 0)]
    fn test_all(input: &str, expected: i32) {
        assert_eq!(solve_example(input), expected);
    }
}
