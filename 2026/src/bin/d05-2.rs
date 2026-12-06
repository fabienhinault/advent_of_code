use aoc2026::input_reader;
use itertools::Itertools;
use regex::{self, Regex};
use std::{
    collections::{HashMap, HashSet},
    io::BufRead,
    println,
};

fn main() {
    let reader = input_reader(file!());
    let solution = solve(reader);
    println!("{solution}");
}

fn nb_digits(n: i32) -> u32 {
    f64::floor(f64::log10(n as f64)) as u32 + 1
}

fn if_4_or_less(f: impl Fn(i32) -> i32) -> impl Fn(i32) -> i32 {
    move |current| {
        let r = f(current);
        if nb_digits(r) <= 4 { r } else { current }
    }
}

fn append_number(arg: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(if_4_or_less(move |current| {
        current * 10_i32.pow(nb_digits(arg)) + arg
    }))
}

fn multiply(arg: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(if_4_or_less(move |current| current * arg))
}

fn divide(arg: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(if_4_or_less(move |current| current / arg))
}

fn substitute(from: String, to: String) -> Box<dyn Fn(i32) -> i32> {
    Box::new(if_4_or_less(move |current| {
        let current_string = current.to_string();
        current_string.replace(&from, &to).parse().unwrap()
    }))
}

fn str_to_fn(button: &str) -> Box<dyn Fn(i32) -> i32> {
    let append = Regex::new("^[0-9]*$").unwrap();
    let times = Regex::new("^\\*[0-9]*$").unwrap();
    let slash = Regex::new("^/[0-9]*$").unwrap();
    let arrow = Regex::new("([0-9]*)\\->([0-9]*)$").unwrap();
    if append.is_match(&button) {
        append_number(button.parse::<i32>().unwrap())
    } else if times.is_match(&button) {
        multiply(button.trim_start_matches('*').parse::<i32>().unwrap())
    } else if slash.is_match(&button) {
        divide(button.trim_start_matches('/').parse::<i32>().unwrap())
    } else if arrow.is_match(&button) {
        let (from, to) = button.split_once("->").unwrap();
        substitute(from.to_owned(), to.to_owned())
    } else if button == "oct" {
        Box::new(if_4_or_less(|current| {
            format!("{current:o}").parse::<i32>().unwrap()
        }))
    } else if button == "bksp" {
        divide(10)
    } else {
        panic!();
    }
}

fn solve(reader: impl BufRead) -> i32 {
    let line = reader.lines().next().unwrap().unwrap();
    let buttons = line
        .split(' ')
        .map(|s| s.trim_start_matches('[').trim_end_matches(']'))
        .map(str_to_fn)
        .collect_vec();
    let mut results: HashSet<i32> = buttons.iter().map(|f| f(0)).collect();
    let mut res_size = 1;
    while results.len() != res_size {
        res_size = results.len();
        let more_results: HashSet<i32> = results
            .iter()
            .cartesian_product(buttons.iter())
            .map(|(x, f)| f(*x))
            .collect();
        results.extend(more_results);
    }
    results.iter().sum()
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
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(solve_example(input), 35332647);
    }

    fn read_sequence(input: &str) -> i32 {
        input
            .split(' ')
            .map(|s| s.trim_start_matches('[').trim_end_matches(']'))
            .fold(0, |acc, button| str_to_fn(button)(acc))
    }

    #[test_case("[9] [bksp]", 0)]
    #[test_case("[bksp]", 0)]
    #[test_case("[oct]", 0)]
    #[test_case("[0->9]", 9)]
    #[test_case("[1->9]", 0)]
    #[test_case("[/2]", 0)]
    #[test_case("[*9]", 0)]
    #[test_case("[9] [*9] [/2] [1->9] [oct] [bksp]", 5)]
    #[test_case("[9] [*9] [/2] [1->9] [oct]", 50)]
    #[test_case("[9] [*9] [/2] [1->9]", 40)]
    #[test_case("[9] [*9] [1->9]", 89)]
    #[test_case("[9] [*9] [/2]", 40)]
    #[test_case("[9] [*9]", 81)]
    #[test_case("[9]", 9)]
    #[test_case("[9] [9] [9] [9] [9] [9]", 9999)]
    #[test_case("[9] [9] [9] [9] [*9]", 9999)]
    #[test_case("[9] [9] [9] [9] [oct]", 9999)]
    #[test_case("[9] [9] [oct]", 143)]
    fn test_all(input: &str, expected: i32) {
        assert_eq!(read_sequence(input), expected);
    }
}
