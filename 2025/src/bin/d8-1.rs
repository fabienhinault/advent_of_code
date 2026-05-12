use itertools::Itertools;
use min_max::max;
use min_max::min;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::ops::Range;
use std::{
    fs,
    io::{self, BufRead},
};

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d8").unwrap());
    let total = total_from_reader(reader, 1000);

    println!("{total}");
}

fn sq_dist(u: &Vec<u64>, v: &Vec<u64>) -> u64 {
    u.iter()
        .zip(v.iter())
        .map(|(x, y)| (if y < x { x - y } else { y - x }).pow(2))
        .sum()
}

fn total_from_reader(reader: impl BufRead, limit: usize) -> usize {
    let coords: Vec<Vec<u64>> = reader
        .lines()
        .map(|l| {
            l.unwrap()
                .split(",")
                .map(|s| s.parse::<u64>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect();
    let mut sq_dists: BTreeMap<u64, Vec<(usize, usize)>> = BTreeMap::new();
    for i in 0..coords.len() {
        for j in (i + 1)..coords.len() {
            let d2 = sq_dist(&coords[i], &coords[j]);
            match sq_dists.get_mut(&d2) {
                Some(v) => v.push((i, j)),
                None => {
                    sq_dists.insert(d2, vec![(i, j)]);
                }
            }
        }
    }
    let mut circuits: Vec<Vec<usize>> = Vec::new();
    let mut counter = 0;
    'outer: for v in sq_dists.values() {
        for (i, j) in v {
            let pos_ci: Option<usize> = circuits
                .iter()
                .find_position(|c| c.contains(i))
                .map(|(i, v)| i);
            let pos_cj: Option<usize> = circuits
                .iter()
                .find_position(|c| c.contains(j))
                .map(|(i, v)| i);
            match pos_ci {
                Some(posi) => match pos_cj {
                    Some(posj) => {
                        if posi != posj {
                            let mut cj = circuits[posj].clone();
                            circuits[posi].append(&mut cj);
                            circuits.remove(posj);
                        } // else nothing to do, i and j are in same circuit
                    }
                    None => {
                        circuits[posi].push(*j);
                    }
                },
                None => match pos_cj {
                    Some(posj) => {
                        circuits[posj].push(*i);
                    }
                    None => {
                        circuits.push(vec![*i, *j]);
                    }
                },
            }

            counter += 1;
            if counter == limit {
                break 'outer;
            }
        }
    }

    let mut circuit_lengths: Vec<(usize, Vec<usize>)> =
        circuits.into_iter().map(|c| (c.len(), c)).collect();
    circuit_lengths.sort();
    circuit_lengths.reverse();
    (0..3).into_iter().map(|k| circuit_lengths[k].0).product()
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test]
    fn test() {
        let input = r#"162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689"#;
        let reader = io::BufReader::new(input.as_bytes());
        let total = total_from_reader(reader, 10);

        assert_eq!(total, 40);
    }
}
