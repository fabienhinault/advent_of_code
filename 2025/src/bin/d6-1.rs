use itertools::Itertools;
use min_max::max;
use min_max::min;
use regex::Regex;
use std::ops::Range;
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
    let spaces = Regex::new("  *").unwrap();
    let mut lines: Vec<Vec<String>> = reader
        .lines()
        .map(|l| {
            spaces
                .split(&l.unwrap().trim().to_owned())
                .map(|s| s.to_owned())
                .collect()
        })
        .collect();

    let last_line: Vec<String> = lines.pop().unwrap();
    let lines: Vec<Vec<u64>> = lines
        .into_iter()
        .map(|l| {
            l.into_iter()
                .map(|s| s.parse::<u64>())
                .map(Result::unwrap)
                .collect()
        })
        .collect();
    let totals: Vec<u64> = last_line
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let nbs = lines.iter().map(|l| l[i]);
            match s.as_str() {
                "+" => nbs.sum(),
                "*" => nbs.product(),
                _ => panic!(),
            }
        })
        .collect();

    //  spaces.split( ... ).map(|s| s.parse::<u64>().unwrap()).collect()
    let total = totals.iter().sum();
    total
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
    fn test() {}
}
