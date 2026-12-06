use aoc2026::input_reader;
use itertools::Itertools;
use regex::{self};
use std::{assert_eq, collections::HashMap, io::BufRead, iter::once, println, vec};

fn main() {
    let reader = input_reader(file!());
    let first_coords: [[i32; 2]; 3] = [[47, 30], [29, 59], [56, 35]];
    let solution = solve(reader, &first_coords, 2026);
    println!("{solution:?}");
}

fn bound(
    corner: i32,
    first_bound_vertex: i32,
    connections: &HashMap<i32, Vec<(i32, i32)>>,
) -> Vec<i32> {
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
    corners: &[(&i32, &Vec<(i32, i32)>)],
    connections: &HashMap<i32, Vec<(i32, i32)>>,
) -> Vec<Vec<i32>> {
    let mut bounds: Vec<Vec<i32>> = vec![];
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

fn remaining(connections: &[(i32, i32)], taken: &[i32]) -> i32 {
    connections
        .iter()
        .map(|(_, t)| *t)
        .filter(|t| !taken.contains(t))
        .exactly_one()
        .unwrap()
}

fn build_grid(bound: &[i32], connections: &HashMap<i32, Vec<(i32, i32)>>) -> Vec<Vec<i32>> {
    let length = bound.len();
    let mut grid = vec![bound.iter().copied().collect_vec()];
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
    grid.push(row.iter().copied().collect_vec());
    for i in 2..length {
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
        grid.push(row.iter().copied().collect_vec());
    }
    grid
}

fn grid_indices(grid: &Vec<Vec<i32>>, value: i32) -> [i32; 2] {
    let i = grid
        .iter()
        .position(|r| r.iter().any(|v| *v == value))
        .unwrap();
    let j = grid[i].iter().position(|v| *v == value).unwrap();
    [i as i32, j as i32]
}

fn solve(reader: impl BufRead, first_coords: &[[i32; 2]; 3], target_id: i32) -> [i32; 2] {
    let lines = reader.lines();
    let connections = lines
        .map(|l| {
            let l = l.unwrap();
            let (from, tos) = l.split_once('-').unwrap();
            let from: i32 = from.parse().unwrap();
            let tos: Vec<i32> = tos.split(',').map(|s| s.parse().unwrap()).collect_vec();
            let tos_clone = tos.clone();
            tos_clone
                .into_iter()
                .map(move |to| (from, to))
                .chain(tos.clone().into_iter().map(move |to| (to, from)))
        })
        .flatten()
        .into_group_map_by(|(f, _)| *f);
    let mut corners: Vec<(&i32, &Vec<(i32, i32)>)> = connections
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .collect_vec();
    corners.sort();
    corners
        .iter_mut()
        .map(|(v, ns)| {
            let mut nns = ns.clone();
            nns.sort();
            (v, nns)
        })
        .collect_vec();
    let bounds = get_bounds(&corners, &connections);
    let grid: Vec<Vec<i32>> = build_grid(&bounds[0], &connections);
    let first_indices = [1, 2, 3]
        .into_iter()
        .map(|v| grid_indices(&grid, v))
        .collect_vec();
    dbg!(&first_indices);

    match target_coords(&grid, first_coords, &first_indices, target_id) {
        Some(coords) => coords,
        None => {
            let mut r = target_coords(
                &grid,
                &first_coords.iter().map(|cs| [cs[1], cs[0]]).collect_vec(),
                &first_indices,
                target_id,
            )
            .unwrap();
            r.reverse();
            r
        }
    }
}

fn target_coords(
    grid: &Vec<Vec<i32>>,
    first_coords: &[[i32; 2]],
    first_indices: &Vec<[i32; 2]>,
    target_id: i32,
) -> Option<[i32; 2]> {
    let x_step = (first_coords[1][0] as f64 - first_coords[0][0] as f64)
        / (first_indices[1][0] as f64 - first_indices[0][0] as f64);
    let x_start = first_coords[1][0] as f64 - (first_indices[1][0] as f64 * x_step);
    assert_eq!(
        x_start + (x_step * first_indices[0][0] as f64),
        first_coords[0][0] as f64
    );
    assert_eq!(
        x_start + (x_step * first_indices[1][0] as f64),
        first_coords[1][0] as f64
    );
    if (x_start + (x_step * first_indices[2][0] as f64) - first_coords[2][0] as f64).abs() > 0.5 {
        return None;
    }

    let y_step = (first_coords[1][1] as f64 - first_coords[0][1] as f64)
        / (first_indices[1][1] as f64 - first_indices[0][1] as f64);
    let y_start = first_coords[0][1] as f64 - (first_indices[0][1] as f64 * y_step);
    assert_eq!(
        y_start + (y_step * first_indices[0][1] as f64),
        first_coords[0][1] as f64
    );
    assert_eq!(
        y_start + (y_step * first_indices[1][1] as f64),
        first_coords[1][1] as f64
    );
    assert_eq!(
        y_start + (y_step * first_indices[2][1] as f64),
        first_coords[2][1] as f64
    );
    let target_indices = grid_indices(&grid, target_id);
    Some([
        (x_start + (x_step * target_indices[0] as f64)) as i32,
        (y_start + (y_step * target_indices[1] as f64)) as i32,
    ])
}

#[cfg(test)]
mod test {
    use super::*;
    use std::{assert_eq, io};

    fn solve_example(input: &str, first_coords: &[[i32; 2]; 3], target_id: i32) -> [i32; 2] {
        solve(
            io::BufReader::new(input.as_bytes()),
            first_coords,
            target_id,
        )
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
        let first_coords: [[i32; 2]; 3] = [[11, 20], [10, 22], [12, 20]];
        assert_eq!(solve_example(input, &first_coords, 7), [12, 22]);
    }

    #[test]
    fn test_div() {
        assert_eq!(-1 / 1, -1);
    }
}
