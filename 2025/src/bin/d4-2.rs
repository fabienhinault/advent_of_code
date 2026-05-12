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
    let mut total: usize = 0;
    let mut accessible_indices: Vec<(usize, usize)> = get_accessible_indices(&grid);
    while !accessible_indices.is_empty() {
        total += accessible_indices.len();
        remove_accessible(&mut grid, &accessible_indices);
        accessible_indices = get_accessible_indices(&grid);
    }
    println!("{total}");
}

fn get_accessible_indices(grid: &Vec<Vec<bool>>) -> Vec<(usize, usize)> {
    grid.iter()
        .enumerate()
        .tuple_windows()
        .map(|((il, l), (im, m), (i_n, n))| {
            izip!(
                l.iter().enumerate(),
                m.iter().enumerate(),
                n.iter().enumerate()
            )
            .tuple_windows()
            .filter(
                |(
                    ((ja, a), (jb, b), (jc, c)),
                    ((jd, d), (je, e), (jf, f)),
                    ((jg, g), (jh, h), (ji, i)),
                )| accessible(a, b, c, d, e, f, g, h, i),
            )
            .map(
                move |(
                    ((ja, a), (jb, b), (jc, c)),
                    ((jd, d), (je, e), (jf, f)),
                    ((jg, g), (jh, h), (ji, i)),
                )| (im.clone(), je.clone()),
            )
        })
        .flatten()
        .collect()
}

fn remove_accessible(grid: &mut Vec<Vec<bool>>, accessible_indices: &Vec<(usize, usize)>) {
    for (i, j) in accessible_indices {
        grid[*i][*j] = false;
    }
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
