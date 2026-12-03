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
    for (i_row0, row) in map.iter().enumerate() {
        for (j_col0, value) in row.iter().enumerate() {
            if *value {
                for i_row1 in 0..=i_row0 {
                    for j_col1 in 0..j_col0 {
                        if map[i_row1][j_col1] {
                            let (dx, dy) = (i_row0 - i_row1, j_col0 - j_col1);
                            let j_col2 = j_col1 + dx;
                            let i_row2 = i_row1.checked_sub(dy);
                            let j_col3 = j_col0 + dx;
                            let i_row3 = i_row0.checked_sub(dy);
                            if let Some(i_row2) = i_row2 {
                                if let Some(i_row3) = i_row3
                                    && j_col3 < map[0].len()
                                {
                                    if map[i_row2][j_col2] && map[i_row3][j_col3] {
                                        square_count += 1;
                                    }
                                }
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
    fn test_example(example_input: (&str, i32)) {
        assert_eq!(solve_example(example_input.0), example_input.1);
    }

    const EXAMPLES: [(&str, i32); 8] = [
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
            ".#...
....#
.....
#....
...#.",
            1,
        ),
        //2
        (
            "..#..
.....
#...#
.....
..#..",
            1,
        ),
        //3
        (
            "....#..
.......
#......
.......
......#
.......
..#....",
            1,
        ),
        (
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            6,
        ),
        (
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            6,
        ),
        (
            "#.###
.##.#
##.##
.#.#.
.##.#",
            5,
        ),
        (
            "#######
#######
#######
#######
#######
#######
#######",
            196,
        ),
    ];
}
