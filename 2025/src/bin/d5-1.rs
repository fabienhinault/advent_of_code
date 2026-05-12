use itertools::Itertools;
use std::ops::Range;
use std::{
    fs,
    io::{self, BufRead},
};

fn is_in_ranges(id: u64, ranges: &Vec<Range<u64>>) -> bool {
    ranges.iter().any(|r| r.contains(&id))
}

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d5").unwrap());
    let lines: Vec<String> = reader.lines().map(|l| l.unwrap()).collect();
    let separator_position = lines.iter().find_position(|l| **l == "").unwrap().0;
    let ranges: Vec<Range<u64>> = (&lines)[..separator_position]
        .iter()
        .map(|l| {
            let mut parts = l.split("-");
            parts.next().unwrap().parse::<u64>().unwrap()
                ..parts.next().unwrap().parse::<u64>().unwrap()
        })
        .collect();
    let total: usize = (&lines)[separator_position + 1..]
        .iter()
        .map(|l| l.parse::<u64>().unwrap())
        .filter(|id| is_in_ranges(*id, &ranges))
        .count();

    println!("{total}");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test() {
        assert!(true);
    }
}
