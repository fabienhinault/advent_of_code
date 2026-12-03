use aoc2026::input_reader;
use itertools::Itertools;
use std::{collections::HashMap, io::BufRead, println};

fn main() {
    let reader = input_reader(file!());
    let solution = solve(reader);
    println!("{solution}");
}

fn solve(reader: impl BufRead) -> i32 {
    let map = reader
        .lines()
        .map(|r| r.unwrap())
        .map(|s| s.chars().map(|c| c == '#').collect_vec())
        .collect_vec();
    let mut square_count = 0;
    for (i_row, row) in map.iter().enumerate() {
        for (j_col, value) in row.iter().enumerate() {
            if *value {
                for ii_row in 0..i_row {
                    if map[ii_row][j_col] {
                        let d = i_row - ii_row;
                        let jj_col = j_col.checked_sub(d);
                        if let Some(jj_col) = jj_col {
                            if map[i_row][jj_col] && map[ii_row][jj_col] {
                                square_count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    square_count
}

#[cfg(test)]
mod test {
    use super::*;
    use std::{assert_eq, io};
    use test_case::test_case;

    fn solve_example(input: &str) -> i32 {
        solve(io::BufReader::new(input.as_bytes()))
    }

    #[test_case(EXAMPLES[0])]
    #[test_case(EXAMPLES[1])]
    #[test_case(EXAMPLES[2])]
    #[test_case(EXAMPLES[3])]
    #[test_case(EXAMPLES[4])]
    #[test_case(EXAMPLES[5])]
    #[test_case(EXAMPLES[6])]
    #[test_case(EXAMPLES[7])]
    #[test_case(EXAMPLES[8])]
    #[test_case(EXAMPLES[9])]
    fn test_example(example_input: (&str, i32)) {
        assert_eq!(solve_example(example_input.0), example_input.1);
    }

    const EXAMPLES: [(&str, i32); 10] = [
        //0
        (
            "#...#
.....
.....
.....
#...#",
            1,
        ),
        //1
        (
            ".#..#
.....
.....
.#..#
.....",
            1,
        ),
        //2
        (
            ".....
.....
.##..
.##..
.....",
            1,
        ),
        //3
        (
            "#.###
.##.#
##.##
.#.#.
.##.#",
            1,
        ),
        (
            "#..#
.##.
.##.
#..#",
            2,
        ),
        (
            "#...#
.....
..#.#
.....
#.#.#",
            2,
        ),
        (
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            2,
        ),
        (
            ".##..
.##.#
.....
#.##.
..##.",
            2,
        ),
        (
            "#.#.#
.....
#.#.#
.....
#.#.#",
            5,
        ),
        (
            "#####
#####
#####
#####
#####",
            30,
        ),
    ];
}
