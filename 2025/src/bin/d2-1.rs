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

fn nb_digits(n: u64) -> u32 {
    f64::floor(f64::log10(n as f64)) as u32 + 1
}

fn next_invalid(from: u64) -> u64 {
    let nb_digits = nb_digits(from);
    match nb_digits % 2 {
        0 => {
            let a = 10_u64.pow(nb_digits / 2);
            let half = from / a;
            let candidate = half * a + half;
            if candidate > from {
                candidate
            } else {
                let half = half + 1;
                next_invalid(half * a)
            }
        }
        1 => next_invalid(first_with_n_digits(nb_digits + 1)),
        _ => panic!(),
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
        assert_eq!(nb_digits(10000), 5);
        assert_eq!(nb_digits(99999), 5);
        assert!(true);
    }

    #[test]
    fn test_next_invalid() {
        assert_eq!(next_invalid(10000), 100100);
        assert_eq!(next_invalid(199999), 200200);
        assert_eq!(next_invalid(109), 1010);
        assert_eq!(next_invalid(99), 1010);
        assert!(true);
    }

    #[test]
    fn test_invalid_ids() {
        assert_eq!(invalid_ids(11, 22), vec![11, 22]);
        assert_eq!(invalid_ids(95, 115), vec![99]);
    }
}
