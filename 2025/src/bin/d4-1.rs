use itertools::Itertools;
use itertools::izip;
use std::{
    fs,
    io::{self, BufRead},
};

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d4").unwrap());
    let mut grid: Vec<Vec<bool>> = reader
        .lines()
        .map(|l| l.unwrap())
        .map(|l| {
            let mut bools: Vec<bool> = l.chars().map(|c| c == '@').collect();
            bools.insert(0, false);
            bools.push(false);
            bools
        })
        .collect();
    let row_len = grid[0].len();
    grid.insert(0, vec![false; row_len]);
    grid.push(vec![false; row_len]);
    let s: usize = grid
        .iter()
        .tuple_windows()
        .map(|(l, m, n)| {
            izip!(l.iter(), m.iter(), n.iter())
                .tuple_windows()
                .filter(|((a, b, c), (d, e, f), (g, h, i))| accessible(a, b, c, d, e, f, g, h, i))
                .count()
        })
        .sum();
    println!("{s}");
}

fn accessible(
    a: &&bool,
    b: &&bool,
    c: &&bool,
    d: &&bool,
    e: &&bool,
    f: &&bool,
    g: &&bool,
    h: &&bool,
    i: &&bool,
) -> bool {
    **e && [a, b, c, d, f, g, h, i].iter().filter(|x| ****x).count() < 4
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test() {
        assert!(true);
    }
}
