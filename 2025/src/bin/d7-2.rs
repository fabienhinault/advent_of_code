use itertools::Itertools;
use min_max::max;
use min_max::min;
use std::ops::Range;
use std::{
    fs,
    io::{self, BufRead},
};

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d7").unwrap());
    let total = total_from_reader(reader);

    println!("{total}");
}

fn total_from_reader(reader: impl BufRead) -> u64 {
    let mut lines: Vec<String> = reader
        .lines()
        .map(|l| l.unwrap().trim().to_owned())
        .enumerate()
        .filter(|(i, l)| i % 2 == 0)
        .map(|(_i, l)| l)
        .collect();
    let first_line: Vec<u64> = lines
        .remove(0)
        .chars()
        .map(|c| if c == 'S' { 1 } else { 0 })
        .collect();
    let final_line = lines
        .iter()
        .fold(first_line, |current_line: Vec<u64>, elt: &String| {
            let mut next_line: Vec<u64> = current_line
                .iter()
                .zip(elt.chars())
                .tuple_windows()
                .map(|((b0, c0), (b1, c1))| {
                    (
                        if c1 == '^' { *b1 } else { 0 } + if c0 != '^' { *b0 } else { 0 },
                        if c0 == '^' { *b0 } else { 0 },
                    )
                })
                .tuple_windows()
                .map(|((_b00, b01), (b10, _b11))| b01 + b10)
                .collect();
            next_line.insert(
                0,
                if elt.chars().nth(1).unwrap() == '^' {
                    current_line[1]
                } else {
                    0
                } + if elt.chars().nth(0).unwrap() != '^' {
                    current_line[0]
                } else {
                    0
                },
            );
            next_line.push(
                if elt.chars().nth(current_line.len() - 2).unwrap() == '^' {
                    current_line[current_line.len() - 2]
                } else {
                    0
                } + if elt.chars().nth(current_line.len() - 1).unwrap() != '^' {
                    current_line[current_line.len() - 1]
                } else {
                    0
                },
            );
            // println!(
            //     "{}",
            //     next_line
            //         .iter()
            //         .map(|b| if *b > 0 {
            //             to_one_char(*b)
            //         } else {
            //             ".".to_owned()
            //         })
            //         .join("")
            // );
            next_line
        });
    final_line.iter().sum()
}

fn to_one_char(n: u64) -> String {
    if n < 10 {
        format!("{n}")
    } else {
        (('a' as u8 + n as u8 - 10) as char).to_string()
    }
}
#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    // #[test]
    // fn test_insert() {
    //     let mut acc = vec![(60u64..61)];
    //     let elt = 50u64..61;
    //     acc = insert_to_optimized_ranges(acc, &elt);
    //     assert!(!acc.is_empty());
    //     assert_eq!(
    //         vec![(60u64..61)],
    //         insert_to_optimized_ranges(vec![], &(60u64..61))
    //     );
    //     assert_eq!(
    //         vec![(60u64..70)],
    //         insert_to_optimized_ranges(vec![(60u64..61)], &(60u64..70))
    //     );
    //     assert_eq!(
    //         vec![(60u64..70)],
    //         insert_to_optimized_ranges(vec![(60u64..61)], &(62u64..70))
    //     );
    // }

    // #[test_case(vec![(60u64..61)], 62u64..70, vec![(60u64..61), (62u64..70)])]
    // fn test_case_insert(acc_before: Vec<Range<u64>>, elt: Range<u64>, acc_after: Vec<Range<u64>>) {
    //     assert_eq!(acc_after, insert_to_optimized_ranges(acc_before, &elt));
    // }

    #[test]
    fn test() {
        let input = r#".......S.......
...............
.......^.......
......1.1......
......^.^......
.....1.2.1.....
.....^.^.^.....
....1.3.3.1....
....^.^...^....
...1.4.361.1...
...^.^...^.^...
..1.5.46d.2.1..
..^...^.....^..
...............
.^.^.^.^.^...^.
..............."#;
        let reader = io::BufReader::new(input.as_bytes());
        let total = total_from_reader(reader);

        assert_eq!(total, 40);
    }
}
