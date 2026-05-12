use itertools::Itertools;
use min_max::max;
use min_max::min;
use regex::Regex;
use std::ops::Range;
use std::usize;
use std::{
    fs,
    io::{self, BufRead},
};

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d6").unwrap());
    let total = total_from_reader(reader);

    println!("{total}");
}

fn total_from_reader(reader: impl BufRead) -> u64 {
    let mut lines: Vec<String> = reader.lines().map(Result::unwrap).collect();

    let last_line: String = lines.pop().unwrap();
    let (last_column, last_operator) = last_line
        .chars()
        .enumerate()
        .filter(|(i, c)| *c != ' ')
        .last()
        .unwrap();
    let last_total = column_total(&lines, last_column, last_operator, last_line.len());
    let totals: Vec<u64> = last_line
        .chars()
        .enumerate()
        .filter(|(i, c)| *c != ' ')
        .tuple_windows()
        .map(|((i, c), (j, d))| column_total(&lines, i, c, j - 1))
        .collect();

    //  spaces.split( ... ).map(|s| s.parse::<u64>().unwrap()).collect()
    let total = totals.iter().sum::<u64>() + last_total;
    total
}

fn column_total(lines: &Vec<String>, i: usize, c: char, j: usize) -> u64 {
    let operands: Vec<u64> = (i..j)
        .into_iter()
        .map(|k| {
            let mut nb: String = lines.iter().map(|l| l.chars().nth(k).unwrap()).collect();
            nb.trim().to_owned()
        })
        .map(|nb| nb.parse::<u64>().unwrap())
        .collect();
    match c {
        '+' => operands.iter().sum(),
        '*' => operands.iter().product(),
        _ => panic!(),
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test]
    fn test_insert() {}

    #[test_case(vec![(2u64..4), (5..7)], (1u64..9), vec![(1u64..9)])]
    fn test_case_insert(acc_before: Vec<Range<u64>>, elt: Range<u64>, acc_after: Vec<Range<u64>>) {
        assert_eq!(acc_after, acc_before);
    }

    #[test]
    fn test() {
        let input = r#"123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  "#;
        let reader = io::BufReader::new(input.as_bytes());
        let total = total_from_reader(reader);

        assert_eq!(total, 3263827);
    }
}
