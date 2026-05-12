use std::{
    fs,
    io::{self, BufRead},
};

fn to_range(s: &str) -> (u64, u64) {
    let mut i = s.split("-");
    (
        i.next().unwrap().parse::<u64>().unwrap(),
        i.next().unwrap().parse::<u64>().unwrap(),
    )
}

fn first_with_n_digits(nb_digits: u32) -> u64 {
    u64::pow(10, nb_digits - 1)
}

fn get_nb_digits(n: u64) -> u32 {
    f64::floor(f64::log10(n as f64)) as u32 + 1
}

fn dividers(n: u32) -> Vec<u32> {
    (1..=n).filter(|i| n % i == 0).collect()
}

fn pattern_lengths(nb_digits: u32) -> Vec<u32> {
    (1..nb_digits).filter(|i| nb_digits % i == 0).collect()
}

// fn is_invalid(n: u64) -> bool {
//     let nb_digits = get_nb_digits(n);
//     let pattern_lengths = pattern_lengths(nb_digits)
// }

fn repeat_pattern(pattern: u64, nb_digits: u32) -> u64 {
    let pattern_length = get_nb_digits(pattern);
    biased_repeat_pattern(pattern, nb_digits, pattern_length)
}

fn biased_repeat_pattern(pattern: u64, nb_digits: u32, pattern_length: u32) -> u64 {
    (0..nb_digits)
        .into_iter()
        .step_by(pattern_length as usize)
        .map(|i| pattern * 10_u64.pow(i))
        .sum()
}

fn next_candidate_invalid_with_length(from: u64, pattern_length: u32) -> u64 {
    let nb_digits = get_nb_digits(from);
    let pattern = get_pattern(from, pattern_length);
    repeat_pattern(pattern, nb_digits)
}

fn get_pattern(from: u64, pattern_length: u32) -> u64 {
    let nb_digits = get_nb_digits(from);
    let a = 10_u64.pow(nb_digits - pattern_length);
    let pattern = from / a;
    pattern
}

fn get_next_to_look(from: u64) -> u64 {
    let nb_digits = get_nb_digits(from);
    let pattern_length = pattern_lengths(nb_digits).last().unwrap().clone();
    let a = 10_u64.pow(nb_digits - pattern_length);
    let pattern = from / a;
    (pattern + 1) * a
}

fn next_invalid(from: u64) -> u64 {
    if from == 0 {
        return 11;
    }
    let nb_digits = get_nb_digits(from);
    let candidates: Vec<u64> = pattern_lengths(nb_digits)
        .into_iter()
        .map(|l| next_candidate_invalid_with_length(from, l))
        .collect();
    let last_candidate = candidates.last().unwrap().clone();
    let o_next = candidates.into_iter().filter(|c| *c > from).min();
    if last_candidate <= from {
        let next_next = next_invalid(get_next_to_look(from));
        match o_next {
            Some(next) if next < next_next => next,
            _ => next_next,
        }
    } else {
        o_next.unwrap()
    }
}

fn invalid_ids(from: u64, to: u64) -> Vec<u64> {
    let mut result = vec![];
    let mut cur = from - 1;
    while cur < to {
        cur = next_invalid(cur);
        if cur <= to {
            result.push(cur);
        }
    }
    result
}

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d2").unwrap());
    let s: u64 = reader
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .split(",")
        .map(to_range)
        .map(|(from, to)| invalid_ids(from, to).into_iter())
        .flatten()
        .sum();
    println!("{s}");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test() {
        assert!(true);
    }

    #[test]
    fn test_nb_digits() {
        assert_eq!(get_nb_digits(10000), 5);
        assert_eq!(get_nb_digits(99999), 5);
        assert_eq!(get_nb_digits(u64::MAX), 20);
        assert!(true);
    }

    #[test]
    fn test_next_invalid() {
        assert_eq!(next_invalid(10000), 11111);
        assert_eq!(next_invalid(100000), 100100);
        assert_eq!(next_invalid(100100), 101010);
        assert_eq!(next_invalid(199999), 200200);
        assert_eq!(next_invalid(109), 111);
        assert_eq!(next_invalid(99), 111);
        assert_eq!(next_invalid(290290), 291291);
    }

    #[test]
    fn test_invalid_ids() {
        assert_eq!(invalid_ids(11, 22), vec![11, 22]);
        assert_eq!(invalid_ids(95, 115), vec![99, 111]);
        assert_eq!(invalid_ids(998, 1012), vec![999, 1010]);
        assert_eq!(invalid_ids(1188511880, 1188511890), vec![1188511885]);
        assert_eq!(invalid_ids(222220, 222224), vec![222222]);
        assert_eq!(invalid_ids(1698522, 1698528), vec![]);
        assert_eq!(invalid_ids(446443, 446449), vec![446446]);
        assert_eq!(invalid_ids(38593856, 38593862), vec![38593859]);
        assert_eq!(invalid_ids(565653, 565659), vec![565656]);

        assert_eq!(invalid_ids(824824821, 824824827), vec![824824824]);
        assert_eq!(invalid_ids(2121212118, 2121212124), vec![2121212121]);
        // assert_eq!(
        //     invalid_ids(288352, 412983),
        //     vec![
        //         289289, 290290, 291291, 292292, 292929, 293293, 294294, 295295, 296296, 297297,
        //         298298, 299299, 300300, 301301, 302302, 303303, 304304, 305305
        //     ]
        // );
        assert!(invalid_ids(288352, 412983).starts_with(&vec![
            289289, 290290, 291291, 292292, 292929, 293293, 294294, 295295, 296296, 297297, 298298,
            299299, 300300, 301301, 302302, 303030, 303303, 304304, 305305
        ]));
    }
}
