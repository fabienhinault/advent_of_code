use std::{
    fs,
    io::{self, BufRead},
};

use itertools::Itertools;

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d1").unwrap());
    let zero_count = zero_count(reader);
    println!("{}", zero_count);
}

// wrong
// returns 0 if last + elt == 0
// partially compensated if next elt is <0 because nb_zeros(0, -1) returns 1
// but nb_zeros(0, 1) returns 0
fn nb_zeros_b(last: i32, elt: i32) -> i32 {
    i32::abs((last + elt).div_euclid(100))
}

// wrong
// returns 0 if last + elt == 100
// partially compensated if next elt is <0 because nb_zeros(0, -1) returns 1
// but nb_zeros(0, 1) returns 0
fn nb_zeros_a(last: i32, elt: i32) -> i32 {
    i32::abs((last + elt - 1).div_euclid(100))
}

fn nb_zeros(last: i32, elt: i32) -> i32 {
    nb_zeros_2026(last, elt)
}

fn nb_zeros_c(last: i32, elt: i32) -> i32 {
    let next = (last + elt).rem_euclid(100);
    if last == 0 {
        if elt > 0 {
            i32::abs((last + elt).div_euclid(100))
        } else {
            i32::abs((last + elt - 1).div_euclid(100)) - 1
        }
    } else {
        if elt > 0 {
            i32::abs((last + elt).div_euclid(100))
        } else {
            i32::abs((last + elt - 1).div_euclid(100))
        }
    }
}

fn nb_zeros_2026(last: i32, mut elt: i32) -> i32 {
    if elt <= 0 {
        elt -= 1
    }
    let mut result = i32::abs((last + elt).div_euclid(100));
    if last == 0 && elt <= 0 {
        result -= 1;
    }
    result
}

fn zero_count(reader: impl BufRead) -> i32 {
    let v = reader
        .lines()
        // .chunks(110)
        // .into_iter()
        // .next()
        // .unwrap()
        .map(|r| r.unwrap())
        .map(|s| s.trim().to_owned())
        .map(|s| s.replace("L", "-"))
        .map(|s| s.replace("R", ""))
        .map(|s| s.parse::<i32>().unwrap())
        .fold(vec![(0, 50, 0)], |mut v, elt| {
            let last = v.last().unwrap().1;
            let new_raw = last + elt;
            let new_mod_100 = new_raw.rem_euclid(100);
            let nb_zeros = nb_zeros(last, elt);
            v.push((elt, new_mod_100, nb_zeros));
            v
        });
    println!("{:?}", v);
    // .fold((50, 0), |(mut current, mut zero_count), elt| {
    //     let mut new = current;
    //     new += elt;
    //     let new_mod_100 = new.rem_euclid(100);
    //     let nb_zeros = i32::abs((new).div_euclid(100));
    //     zero_count += nb_zeros.abs();
    //     (new_mod_100, zero_count)
    // });
    //zero_count + if current == 0 { 1 } else { 0 }
    v.iter().map(|(_, _, zc)| *zc).sum::<i32>()
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test]
    fn print_result_nb_zeros() {
        let expected: [[i32; 3]; 21] = [
            [40, -141, 2],
            [40, -140, 2],
            [40, -139, 1],
            [40, -41, 1],
            [40, -40, 1],
            [40, -39, 0],
            [40, 59, 0],
            [40, 60, 1],
            [40, 61, 1],
            [40, 159, 1],
            [40, 160, 2],
            [40, 161, 2],
            [0, -101, 1],
            [0, -100, 1],
            [0, -99, 0],
            [0, -1, 0],
            [0, 0, 0],
            [0, 1, 0],
            [0, 99, 0],
            [0, 100, 1],
            [0, 101, 1],
        ];
        let to_print = expected
            .into_iter()
            .map(|[last, elt, expected_nb_zeros]| {
                [
                    last,
                    elt,
                    expected_nb_zeros,
                    nb_zeros_c(last, elt),
                    nb_zeros_a(last, elt),
                    nb_zeros_b(last, elt),
                ]
            })
            .collect::<Vec<_>>();
        for [last, elt, expected_nb_zeros, c, a, b] in to_print {
            println!("{last}\t{elt}\t{expected_nb_zeros}\t{c}\t{a}\t{b}");
        }
    }

    #[test_case(40, -141, 2)]
    #[test_case(40, -140, 2)]
    #[test_case(40, -139, 1)]
    #[test_case(40, -41, 1)]
    #[test_case(40, -40, 1)]
    #[test_case(40, -39, 0)]
    #[test_case(40, 59, 0)]
    #[test_case(40, 60, 1)]
    #[test_case(40, 61, 1)]
    #[test_case(40, 159, 1)]
    #[test_case(40, 160, 2)]
    #[test_case(40, 161, 2)]
    #[test_case(0, -101, 1)]
    #[test_case(0, -100, 1)]
    #[test_case(0, -99, 0)]
    #[test_case(0, -1, 0)]
    #[test_case(0, 0, 0)] //
    fn test_nb_zeros(last: i32, elt: i32, expected_nb_zeros: i32) {
        assert_eq!(nb_zeros(last, elt), expected_nb_zeros);
        assert_eq!(nb_zeros_c(last, elt), nb_zeros_2026(last, elt));
    }

    #[test_case(0, 1, 0)]
    #[test_case(0, 99, 0)]
    #[test_case(0, 100, 1)]
    #[test_case(0, 101, 1)]
    fn test_nb_zeros_more(last: i32, elt: i32, expected_nb_zeros: i32) {
        assert_eq!(nb_zeros(last, elt), expected_nb_zeros);
    }

    #[test]
    fn test_example() {
        let reader = io::BufReader::new(
            "L68
        L30
        R48
        L5
        R60
        L55
        L1
        L99
        R14
        L82"
            .as_bytes(),
        );
        let zc = zero_count(reader);
        assert_eq!(zc, 6);
    }

    #[test]
    fn test_l51() {
        let reader = io::BufReader::new("L51".as_bytes());
        let zc = zero_count(reader);
        assert_eq!(zc, 1);
    }

    #[test]
    fn test_l50() {
        let reader = io::BufReader::new("L50".as_bytes());
        let zc = zero_count(reader);
        assert_eq!(zc, 1);
    }

    #[test]
    fn test_r50() {
        let reader = io::BufReader::new("R50".as_bytes());
        let zc = zero_count(reader);
        assert_eq!(zc, 1);
    }

    #[test]
    fn test_l50_r1_l1() {
        let reader = io::BufReader::new(
            "L50
        R1
        L1"
            .as_bytes(),
        );
        let zc = zero_count(reader);
        assert_eq!(zc, 2);
    }
    #[test]
    fn test_l50_l1_r1() {
        let reader = io::BufReader::new(
            "L50
        L1
        R1"
            .as_bytes(),
        );
        let zc = zero_count(reader);
        assert_eq!(zc, 2);
    }

    #[test]
    fn test() {}
}
