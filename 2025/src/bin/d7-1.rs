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
    let first_line: Vec<bool> = lines.remove(0).chars().map(|c| c == 'S').collect();
    // let start_position = first_line
    //     .char_indices()
    //     .find(|(i, c)| *c == 'S')
    //     .unwrap()
    //     .0;
    let (total, final_line) = lines.iter().fold(
        (0u64, first_line),
        |(mut counter, current_line): (u64, Vec<bool>), elt| {
            let mut next_line: Vec<bool> = current_line
                .iter()
                .zip(elt.chars())
                .tuple_windows()
                .map(|((b0, c0), (b1, c1))| {
                    let result = (
                        (*b1 && c1 == '^') || (*b0 && c0 != '^'),
                        (*b0 && c0 == '^') || (*b1 && c1 != '^'),
                    );
                    if *b1 && c1 == '^' {
                        counter += 1;
                    }
                    result
                })
                .tuple_windows()
                .map(|((_b00, b01), (b10, _b11))| b01 || b10)
                .collect();
            next_line.insert(
                0,
                (current_line[1] && elt.chars().nth(1).unwrap() == '^')
                    || (current_line[0] && elt.chars().nth(0).unwrap() != '^'),
            );
            next_line.push(
                (current_line[current_line.len() - 2]
                    && elt.chars().nth(current_line.len() - 2).unwrap() == '^')
                    || (current_line[current_line.len() - 1]
                        && elt.chars().nth(current_line.len() - 1).unwrap() != '^'),
            );
            println!(
                "{}",
                next_line
                    .iter()
                    .map(|b| if *b { '|' } else { '.' })
                    .collect::<String>()
            );
            (counter, next_line)
        },
    );
    total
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
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
..............."#;
        let reader = io::BufReader::new(input.as_bytes());
        let total = total_from_reader(reader);

        assert_eq!(total, 21);
    }
}
