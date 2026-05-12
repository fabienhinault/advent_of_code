use itertools::Itertools;
use itertools::PutBack;
use min_max::max;
use min_max::min;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::ops::Range;
use std::ops::RangeInclusive;
use std::{
    fs,
    io::{self, BufRead},
};

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d9").unwrap());
    let total = total_from_reader(reader);

    println!("{total}");
}

fn direction_coord(i_coord: usize, x: &i64, y: &i64) -> i8 {
    (if x == y {
        0
    } else {
        (i_coord as i64 - 1) + (y - x).signum()
    }) as i8
}

#[derive(Clone, Debug)]
enum Tile {
    Red,
    Green(Option<i8>),
    External,
    None,
}

//                     ->
// direction of vector pq
// +1 means one quarter turn from the X axis to the Y axis.
// Following the site's drawing convention, Y axis pointing downward, this means clockwise.
// -1 means one quarter turn from X to -Y (counter-clockwise)
fn direction(p: &[i64], q: &[i64]) -> i8 {
    p.iter()
        .zip(q.iter())
        .enumerate()
        .map(|(i_coord, (x, y))| direction_coord(i_coord, x, y))
        .sum()
}

fn get_tile<'a>(tiles: &'a Vec<Vec<Tile>>, coords: &[i64]) -> &'a Tile {
    &tiles[coords[0] as usize][coords[1] as usize]
}

fn get_tile_mut<'a>(tiles: &'a mut Vec<Vec<Tile>>, coords: &[i64]) -> &'a mut Tile {
    &mut tiles[coords[0] as usize][coords[1] as usize]
}

fn rectangle_area(u: &Vec<i64>, v: &Vec<i64>) -> u64 {
    u.iter()
        .zip(v.iter())
        .map(|(x, y)| y.abs_diff(*x) + 1)
        .product()
}

fn is_rectangle_without_external(externals: &BTreeSet<(i64, i64)>, p: &[i64], q: &[i64]) -> bool {
    !segment(p, q).any(|point| externals.contains(&(point[0], point[1])))
}

fn total_from_reader(reader: impl BufRead) -> u64 {
    let mut red_coords: Vec<Vec<i64>> = reader
        .lines()
        .map(|l| {
            l.unwrap()
                .split(",")
                .map(|s| s.parse::<i64>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect();
    red_coords.push(red_coords[0].clone());
    red_coords.push(red_coords[1].clone());
    let x_min = red_coords.iter().map(|p| p[0]).min().unwrap();
    let x_max = red_coords.iter().map(|p| p[0]).max().unwrap();
    let y_min = red_coords.iter().map(|p| p[1]).min().unwrap();
    let y_max = red_coords.iter().map(|p| p[1]).max().unwrap();
    println!("{:?}", red_coords);
    let mut tiles: HashMap<(i64, i64), Tile> = HashMap::new();
    let mut green_tiles_coords: VecDeque<Vec<i64>> = VecDeque::new();
    // for coord in red_coords.iter() {
    //     tiles.insert((coord[0], coord[1]), Tile::Red);
    // }
    let red_dirs: Vec<i8> = red_coords
        .iter()
        .tuple_windows()
        .map(|(p, q)| direction(p, q))
        .collect();
    println!("{:?}", red_dirs);
    println!("");
    let red_dir_diffs: Vec<i8> = red_dirs
        .iter()
        .tuple_windows()
        .map(|(dir1, dir2)| dir_diff(*dir1, *dir2))
        .collect();

    println!("{:?}", red_dir_diffs);
    println!("");

    let hist_red_dirs: Vec<i8> =
        red_dir_diffs
            .iter()
            .fold(vec![red_dirs[0]], |mut acc: Vec<i8>, elt| {
                acc.push(acc.last().unwrap() + elt);
                acc
            });

    println!("{:?}", hist_red_dirs);
    println!("");
    // in input data, as in the example, the red tile line turns clockwise, which means they have the interior at their right (dir + 1)
    assert_eq!(hist_red_dirs.last().unwrap() - hist_red_dirs[0], 4);

    red_coords
        .iter()
        .tuple_windows()
        .zip(red_dirs.iter())
        .for_each(|((p, q), dir)| {
            for point in segment(p, q) {
                tiles.insert((point[0], point[1]), Tile::Green(Some(*dir + 1)));
                green_tiles_coords.push_back(point);
            }
        });
    let mut externals: BTreeSet<(i64, i64)> = BTreeSet::new();
    while !green_tiles_coords.is_empty() {
        let coords = green_tiles_coords.pop_front().unwrap();
        let tile = &tiles.get(&(coords[0], coords[1]));
        let neighbour_coords = match tile {
            Some(Tile::Green(dir)) => match dir {
                Some(dir) => get_neighbour_coords(&coords, *dir),
                None => panic!(),
            },
            _ => panic!(),
        };
        let external_coords = match tile {
            Some(Tile::Green(dir)) => match dir {
                Some(dir) => get_external_coords(&coords, *dir),
                None => panic!(),
            },
            _ => panic!(),
        };
        if external_coords[0] <= x_max && external_coords[1] <= y_max {
            let external = tiles.get(&(external_coords[0], external_coords[1]));
            if let None = external {
                tiles.insert((external_coords[0], external_coords[1]), Tile::External);
                externals.insert((external_coords[0], external_coords[1]));
            }
        }
        let neighbour = tiles.get(&(neighbour_coords[0], neighbour_coords[1]));
        if let None = neighbour {
            tiles.insert(
                (neighbour_coords[0], neighbour_coords[1]),
                Tile::Green(None),
            );
        }
    }

    println!("{:?}", externals.len());
    // println!("");

    (0..red_coords.len())
        .map(|i| ((i + 1)..red_coords.len()).map(move |j| (i, j)))
        .flatten()
        .map(|(i, j)| (red_coords[i].clone(), red_coords[j].clone()))
        .filter(|(p, q)| is_rectangle_without_external(&externals, p, q))
        .map(|(p, q)| rectangle_area(&p, &q))
        .max()
        .unwrap()
}

const NEIGHBOURS_COORDS: [[i64; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

fn get_neighbour_coords(coords: &[i64], dir: i8) -> Vec<i64> {
    coords
        .iter()
        .zip(NEIGHBOURS_COORDS[(dir.rem_euclid(4)) as usize].iter())
        .map(|(x, dx)| x + dx)
        .collect()
}

fn get_external_coords(coords: &[i64], dir: i8) -> Vec<i64> {
    coords
        .iter()
        .zip(NEIGHBOURS_COORDS[(dir.rem_euclid(4)) as usize].iter())
        .map(|(x, dx)| x - dx)
        .collect()
}

fn segment(p: &[i64], q: &[i64]) -> impl Iterator<Item = Vec<i64>> {
    segment_coord(p[0], q[0])
        .map(|x| segment_coord(p[1], q[1]).map(move |y| vec![x, y]))
        .flatten()
}

fn segment_coord(x0: i64, x1: i64) -> RangeInclusive<i64> {
    if x0 <= x1 { x0..=x1 } else { x1..=x0 }
}

fn dir_diff(dir1: i8, dir2: i8) -> i8 {
    (((dir2 - dir1).rem_euclid(4) + 2).rem_euclid(4)) - 2
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test]
    fn test() {
        let input = r#"7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3"#;
        let reader = io::BufReader::new(input.as_bytes());
        let total = total_from_reader(reader);

        assert_eq!(total, 24);
    }

    #[test]
    fn test_reverse() {
        let input = r#"7,3
2,3
2,5
9,5
9,7
11,7
11,1
7,1"#;
        let reader = io::BufReader::new(input.as_bytes());
        let total = total_from_reader(reader);

        assert_eq!(total, 0);
    }

    #[test_case(&[7,1], &[11,1], 0)]
    #[test_case(&[11,1], &[11,7], 1)]
    fn test_direction(p: &[i64], q: &[i64], expected: i8) {
        assert_eq!(direction(p, q), expected);
    }
    #[test_case(-1, 2, -1; "minus one to two")]
    #[test_case(1, -2, 1)]
    fn test_dir_diff(d1: i8, d2: i8, expected: i8) {
        assert_eq!(dir_diff(d1, d2), expected);
    }
}
