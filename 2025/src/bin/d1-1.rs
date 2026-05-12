use std::{
    fs,
    io::{self, BufRead},
};

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d1").unwrap());
    let (current, zero_count) = reader
        .lines()
        .map(|r| r.unwrap())
        .map(|s| s.replace("L", "-"))
        .map(|s| s.replace("R", ""))
        .map(|s| s.parse::<i32>().unwrap())
        .fold((50, 0), |(mut current, mut zero_count), elt| {
            current += elt;
            current %= 100;
            if current == 0 {
                zero_count += 1;
            }
            (current, zero_count)
        });
    println!("{}", zero_count);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test() {
        assert!(true);
    }
}
