use aoc2026::input_reader;
use itertools::Itertools;
use regex::{self, Regex};
use std::{
    collections::{HashMap, HashSet},
    io::BufRead,
    iter::once,
    println, vec,
};

fn main() {
    let reader = input_reader(file!());
    let solution = solve(reader);
    println!("{solution}");
}

fn bound(
    corner: usize,
    first_bound_vertex: usize,
    connections: &HashMap<usize, Vec<(usize, usize)>>,
) -> Vec<usize> {
    let mut res = vec![corner, first_bound_vertex];
    let mut previous = corner;
    let mut current = first_bound_vertex;
    let mut neighbours = connections
        .get(&current)
        .unwrap()
        .iter()
        .map(|(_, t)| *t)
        .collect_vec();
    while neighbours.len() == 3 {
        let next = *neighbours
            .iter()
            .filter(|n| connections.get(n).unwrap().len() < 4 && **n != previous)
            .exactly_one()
            .unwrap();
        res.push(next);
        previous = current;
        current = next;
        neighbours = connections
            .get(&current)
            .unwrap()
            .iter()
            .map(|(_, t)| *t)
            .collect_vec();
    }
    res
}

fn get_bounds(
    corners: &[(&usize, &Vec<(usize, usize)>)],
    connections: &HashMap<usize, Vec<(usize, usize)>>,
) -> Vec<Vec<usize>> {
    let mut bounds: Vec<Vec<usize>> = vec![];
    bounds.push(bound(*corners[0].0, corners[0].1[0].1, &connections));
    while bounds.last().unwrap().last().unwrap() != corners[0].0 {
        let [.., last_bound_vertex, last_corner] = bounds.last().unwrap()[..] else {
            panic!();
        };
        let bound_first_bound_vertex = connections
            .get(&last_corner)
            .unwrap()
            .iter()
            .map(|(_, t)| *t)
            .filter(|v| *v != last_bound_vertex)
            .exactly_one()
            .unwrap();
        bounds.push(bound(last_corner, bound_first_bound_vertex, connections));
    }
    bounds
}

fn remaining(connections: &[(usize, usize)], taken: &[usize]) -> usize {
    connections
        .iter()
        .map(|(_, t)| *t)
        .filter(|t| !taken.contains(t))
        .exactly_one()
        .unwrap()
}

fn build_grid(bound: &[usize], connections: &HashMap<usize, Vec<(usize, usize)>>) -> usize {
    let length = bound.len();
    let middle_index = (length - 1) / 2;
    let mut first_corner = bound[0];
    let mut last_corner = *bound.last().unwrap();
    first_corner = remaining(connections.get(&first_corner).unwrap(), &[bound[1]]);
    last_corner = remaining(connections.get(&last_corner).unwrap(), &[bound[length - 2]]);
    let inners = bound
        .windows(3)
        .map(|w| remaining(connections.get(&w[1]).unwrap(), &[w[0], w[2]]));
    let mut previous = bound.iter().copied().collect_vec();
    let mut row = once(first_corner)
        .chain(inners)
        .chain(once(last_corner))
        .collect_vec();
    for i in 2..=middle_index {
        first_corner = remaining(
            connections.get(&first_corner).unwrap(),
            &[row[1], previous[0]],
        );
        last_corner = remaining(
            connections.get(&last_corner).unwrap(),
            &[row[length - 2], previous[length - 1]],
        );
        let inners = row.windows(3).enumerate().map(|(i, w)| {
            remaining(
                connections.get(&w[1]).unwrap(),
                &[w[0], w[2], previous[i + 1]],
            )
        });
        let tmp_previous = row.iter().copied().collect_vec();
        row = once(first_corner)
            .chain(inners)
            .chain(once(last_corner))
            .collect_vec();
        previous = tmp_previous;
    }
    row[middle_index]
}

fn solve(reader: impl BufRead) -> i32 {
    let lines = reader.lines();
    let connections = lines
        .map(|l| {
            let l = l.unwrap();
            let (from, tos) = l.split_once('-').unwrap();
            let from: usize = from.parse().unwrap();
            let tos: Vec<usize> = tos.split(',').map(|s| s.parse().unwrap()).collect_vec();
            let tos_clone = tos.clone();
            tos_clone
                .into_iter()
                .map(move |to| (from, to))
                .chain(tos.clone().into_iter().map(move |to| (to, from)))
        })
        .flatten()
        .into_group_map_by(|(f, _)| *f);
    let corners: Vec<(&usize, &Vec<(usize, usize)>)> = connections
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .collect_vec();
    let bounds = get_bounds(&corners, &connections);
    build_grid(&bounds[0], &connections) as i32
}

#[cfg(test)]
mod test {
    use super::*;
    use std::{assert_eq, io};
    use test_case::test_case;

    fn solve_example(input: &str) -> i32 {
        solve(io::BufReader::new(input.as_bytes()))
    }

    #[test]
    fn test_example() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(solve_example(input), 6);
    }

    #[test_case("[9] [bksp]", 0)]
    fn test_all(input: &str, expected: i32) {
        assert_eq!(solve_example(input), expected);
    }
}
