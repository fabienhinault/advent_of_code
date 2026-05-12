use itertools::Itertools;
use min_max::max;
use min_max::min;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::ops::Range;
use std::{
    fs,
    io::{self, BufRead},
};

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d9").unwrap());
    let total = total_from_reader(reader);

    println!("{total}");
}

fn rectangle_area(u: &Vec<u64>, v: &Vec<u64>) -> u64 {
    u.iter()
        .zip(v.iter())
        .map(|(x, y)| y.abs_diff(*x) + 1)
        .product()
}

fn total_from_reader(reader: impl BufRead) -> u64 {
    let coords: Vec<Vec<u64>> = reader
        .lines()
        .map(|l| {
            l.unwrap()
                .split(",")
                .map(|s| s.parse::<u64>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect();
    (0..coords.len())
        .map(|i| {
            ((i + 1)..coords.len())
                .map(|j| rectangle_area(&coords[i], &coords[j]))
                .max()
        })
        .filter(|max| max.is_some())
        .map(|max| max.unwrap())
        .max()
        .unwrap()
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test]
    fn test() {
        let input = r#"7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3"#;
        let reader = io::BufReader::new(input.as_bytes());
        let total = total_from_reader(reader);

        assert_eq!(total, 50);
    }
}
