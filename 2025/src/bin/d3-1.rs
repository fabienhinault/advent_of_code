use std::{
    fs,
    io::{self, BufRead},
};

use itertools::Itertools;

fn get_sub_joltage(sub: &str) {}

fn get_naive_max_combination(sub: &str, k: usize) -> String {
    sub.chars()
        .combinations(k)
        .max()
        .unwrap()
        .into_iter()
        .join("")
}

fn get_max_combination(sub: &str, k: usize) -> String {
    if k == 0 {
        return "".to_owned();
    }
    let max_char = sub[..=sub.len() - k].chars().max().unwrap();
    let (i, c) = sub.char_indices().find(|(_, c)| *c == max_char).unwrap();
    format!("{c}{}", get_max_combination(&sub[i + 1..], k - 1))
}

fn get_naive_joltage(s: &str) -> u64 {
    let max_combination = get_naive_max_combination(s, 12);
    max_combination.parse::<u64>().unwrap()
}

fn get_joltage(s: &str) -> u64 {
    let max_combination = get_max_combination(s, 12);
    max_combination.parse::<u64>().unwrap()
}

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d3").unwrap());
    let s: u64 = reader
        .lines()
        .map(|l| l.unwrap())
        .map(|s| get_joltage(&s))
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
    fn test_get_joltage() {
        assert_eq!(get_joltage("987654321111111"), 987654321111);
        assert_eq!(get_joltage("811111111111119"), 811111111119);
        assert_eq!(get_joltage("234234234234278"), 434234234278);
        assert_eq!(get_joltage("818181911112111"), 888911112111);
        assert_eq!(get_joltage("818181911112111"), 888911112111);
        assert_eq!(
            get_joltage(
                "4641144244413454444424423342544444342452422334233433444444444433441244134444334334433442445541322435"
            ),
            655555432435
        );
        assert_eq!(
            get_joltage(
                "5342626167342261132346432442524535654423854254336833422424525424435362223322423132824617223244222225"
            ),
            888744222225
        );
    }

    #[test]
    fn test_against_naive_joltage() {
        let reader = io::BufReader::new(fs::File::open("input/d3").unwrap());
        reader
            .lines()
            .map(|l| l.unwrap())
            .map(|l| l[..24].to_owned())
            .for_each(|l| assert_eq!(get_naive_joltage(&l), get_joltage(&l)));
    }

    #[test]
    fn test_get_naive_joltage() {
        assert_eq!(get_naive_joltage("987654321111111"), 987654321111);
        assert_eq!(get_naive_joltage("811111111111119"), 811111111119);
        assert_eq!(get_naive_joltage("234234234234278"), 434234234278);
        assert_eq!(get_naive_joltage("818181911112111"), 888911112111);
        assert_eq!(get_naive_joltage("818181911112111"), 888911112111);
        assert_eq!(get_naive_joltage("4641144244413454444424"), 644454444424);
        assert_eq!(get_naive_joltage("53426261673422611323464"), 742611323464);
        assert_eq!(get_naive_joltage("325333432553333434344445"), 555434344445);
        assert_eq!(get_naive_joltage("3125446612343355332433423"), 665533433423);
        assert_eq!(
            get_naive_joltage("21214332222662212122262232"),
            get_joltage("21214332222662212122262232"),
        );
        assert_eq!(
            get_naive_joltage("312132229342223122224462323"),
            get_joltage("312132229342223122224462323"),
        );
        assert_eq!(
            get_naive_joltage("4343754227224325253462446556"),
            get_joltage("4343754227224325253462446556"),
        );
        assert_eq!(
            //                 12345678901234567890123456789
            get_naive_joltage("42339453334533334673535423745"),
            get_joltage("42339453334533334673535423745")
        );
        // assert_eq!(
        //     get_naive_joltage(
        //         "5342626167342261132346432442524535654423854254336833422424525424435362223322423132824617223244222225"
        //     ),
        //     888744222225
        // );
    }
}
