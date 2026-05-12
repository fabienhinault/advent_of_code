use itertools::Itertools;
use md5::compute;
use regex::Regex;
use std::{
    backtrace,
    collections::{HashSet, VecDeque},
    env::set_current_dir,
    fs,
    io::{self, BufRead},
    thread::JoinHandle,
};

#[derive(Clone, PartialEq)]
enum Fixed {
    NotFixed,
    ManuallyFixed(u64),
    ConstraintFixed(u64),
}

impl From<Fixed> for u64 {
    fn from(value: Fixed) -> Self {
        match value {
            Fixed::NotFixed => 0,
            Fixed::ManuallyFixed(v) => v,
            Fixed::ConstraintFixed(v) => v,
        }
    }
}

impl From<&Fixed> for u64 {
    fn from(value: &Fixed) -> Self {
        match value {
            Fixed::NotFixed => 0,
            Fixed::ManuallyFixed(v) => *v,
            Fixed::ConstraintFixed(v) => *v,
        }
    }
}

#[derive(Clone)]
struct PathSearchStep {
    buttons: Vec<Vec<usize>>,
    joltages_goal: Vec<u64>,
    joltage_buttons: Vec<Vec<usize>>,
    maxes: Vec<u64>,
    fixed: Vec<Fixed>,
    positions: Vec<usize>,
}

impl PathSearchStep {
    fn first(buttons: Vec<Vec<usize>>, joltages_goal: Vec<u64>) -> Self {
        let joltage_buttons = create_joltage_buttons(&joltages_goal, &buttons);
        let fixed = vec![Fixed::NotFixed; buttons.len()];
        let positions = vec![];
        Self::new(buttons, joltages_goal, joltage_buttons, fixed, positions)
    }

    fn new(
        buttons: Vec<Vec<usize>>,
        joltages_goal: Vec<u64>,
        joltage_buttons: Vec<Vec<usize>>,
        fixed: Vec<Fixed>,
        positions: Vec<usize>,
    ) -> Self {
        let len = buttons.len();
        let mut step = Self {
            buttons,
            joltages_goal,
            joltage_buttons,
            maxes: vec![0; len],
            fixed,
            positions,
        };
        step.update_maxes();
        step
    }

    fn with(&self, position: usize, fixed: Fixed) -> Self {
        let mut alter_ego = self.clone();
        alter_ego.set(position, fixed);
        alter_ego.update_maxes();
        alter_ego
    }

    fn with_decremented(&self) -> Self {
        let mut step = self.clone();
        let last_position = step.positions.last().unwrap();
        match step.fixed[*last_position] {
            Fixed::ManuallyFixed(value) => {
                step.fixed[*last_position] = Fixed::ManuallyFixed(value -1);
                step.update_maxes();
                step
            }
            _ => panic!(),
        }
    }

    fn set(&mut self, position: usize, fixed: Fixed) {
        self.fixed[position] = fixed;
        self.positions.push(position);
        self.update_maxes();
    }

    fn is_complete(&self) -> bool {
        self.fixed.iter().all(|x| *x != Fixed::NotFixed)
    }

    fn update_maxes(&mut self) {
        let remaining_joltages: Vec<u64> = self
            .joltages_goal
            .iter()
            .zip(self.joltages().iter())
            .map(|(jg, j)| jg - j)
            .collect();
        self.maxes = self
            .buttons
            .iter()
            .map(|button| {
                button
                    .iter()
                    .map(|i_joltage| remaining_joltages[*i_joltage])
                    .min()
                    .unwrap()
            })
            .collect();
    }

    fn resolve_all_constraints(&self) -> Result<PathSearchStep, ()> {
        let mut current = self.clone();
        loop {
            match current.resolve_one_constraint() {
                Err(()) => {
                    return Err(());
                }
                Ok((resolved, false)) => {
                    return Ok(resolved);
                }
                Ok((resolved, true)) => {
                    current = resolved;
                }
            }
        }
    }

    fn remaining_joltage(&self, i_joltage: usize) -> u64 {
        self.joltages_goal[i_joltage]
            - self.joltage_buttons[i_joltage]
                .iter()
                .map(|i_button| u64::from(self.fixed[*i_button].clone()))
                .sum::<u64>()
    }

    fn resolve_one_constraint(&self) -> Result<(PathSearchStep, bool), ()> {
        for (i_jg, button_indexes) in self.joltage_buttons.iter().enumerate() {
            if button_indexes
                .iter()
                .filter(|i_button| self.fixed[**i_button] == Fixed::NotFixed)
                .count()
                == 1
            {
                let i_button_remainding = button_indexes
                    .iter()
                    .find(|i_button| self.fixed[**i_button] == Fixed::NotFixed)
                    .unwrap();
                let remaining = self.remaining_joltage(i_jg);
                if remaining <= self.maxes[*i_button_remainding] {
                    return Ok((
                        self.with(*i_button_remainding, Fixed::ConstraintFixed(remaining)),
                        true,
                    ));
                } else {
                    return Err(());
                }
            }
        }
        Ok((self.clone(), false))
    }

    fn to_next(&self) -> Option<PathSearchStep> {
        let position = self
            .fixed
            .iter()
            .position(|x| *x == Fixed::NotFixed)
            .unwrap();
        let value = self.maxes[position];
        let mut next_no_constraints = self.with(position, Fixed::ManuallyFixed(value));
        loop {
            let resolved = next_no_constraints.resolve_all_constraints();
            match resolved {
                Ok(resolved) => return Some(resolved),
                Err(_) if next_no_constraints.last() == Some(&Fixed::ManuallyFixed(0)) => {
                    let backward = self.backward();
                    match backward {
                        Some(backward) => {
                            next_no_constraints = backward;
                        }
                        None => {
                            return None;
                        }
                    }
                }
                Err(_) => {
                    next_no_constraints = next_no_constraints.with_decremented();
                }
            }
        }
    }

    fn backstepped(&self) -> PathSearchStep {
        let mut step = self.clone();
        let position = step.positions.pop().unwrap();
        step.fixed[position] = Fixed::NotFixed;
        step
    }

    fn last(&self) -> Option<&Fixed> {
        self.positions.last().map(|pos| &self.fixed[*pos])
    }

    fn backward(&self) -> Option<PathSearchStep> {
        let mut current = self.clone();
        while let Some(last) = current.last() {
            match last {
                Fixed::NotFixed => panic!(),
                Fixed::ManuallyFixed(v) => {
                    if *v == 0 {
                        current = current.backstepped();
                    } else {
                        return Some(current.with_decremented());
                    }
                }
                Fixed::ConstraintFixed(_) => {
                    current = current.backstepped();
                }
            }
        }
        None
    }

    fn to_next_path(&self) -> Option<Vec<u64>> {
        let mut current = self.clone();
        loop {
            let next = current.to_next();
            match next {
                Some(next) if next.is_complete() => {
                    if next.joltages_goal == next.joltages() {
                        return Some(next.fixed.into_iter().map(|f| f.into()).collect());
                    } else {
                        match current.backward() {
                            Some(backward) => {current = backward;}
                            None => {
                                return None;
                            }
                        }
                    }
                }
                Some(next) => {
                    current = next;
                }
                None => {
                    return None;
                }
            }
        }
    }

    fn joltages(&self) -> Vec<u64> {
        let mut joltages = vec![0u64; self.joltages_goal.len()];
        self.fixed
            .iter()
            .zip(self.buttons.iter())
            .for_each(|(fixed, button)| {
                for i_joltage in button {
                    joltages[*i_joltage] += u64::from(fixed);
                }
            });
        joltages
    }
}

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d10").unwrap());
    let total = total_from_reader(reader);

    println!("{total}");
}

fn add_joltages(joltages: &mut [u64], button: &[usize]) {
    for i in button {
        joltages[*i] += 1;
    }
}

fn complete_path(path: &mut [u64], buttons: &[Vec<usize>], joltages_sum: u64) {
    path[path.len() - 1] = (joltages_sum
        - buttons_multi_count(
            &buttons[..(buttons.len() - 1)],
            &path[..(buttons.len() - 1)],
        ))
        / (buttons.last().unwrap().len() as u64);
}

fn next_path(buttons: &[Vec<usize>], joltages_sum: u64, mut path: Vec<u64>) -> Vec<u64> {
    let path_len = path.len();
    if path[path_len - 1] != 0 {
        path[path_len - 2] += 1;
        complete_path(&mut path, buttons, joltages_sum);
    } else {
        let position_last_non_zero = path.iter().rposition(|n| *n != 0).unwrap();
        path[position_last_non_zero - 1] += 1;
        path[position_last_non_zero..].fill(0);
        complete_path(&mut path, buttons, joltages_sum);
    }
    path
}

fn buttons_multi_count(buttons: &[Vec<usize>], path: &[u64]) -> u64 {
    buttons
        .iter()
        .zip(path.iter())
        .map(|(button, n)| button.len() as u64 * n)
        .sum()
}

fn shortest_path_len(joltages_goal: &[u64], buttons: &[Vec<usize>], max: usize) -> usize {
    // for each i_jg, the list of indexes of buttons which increment joltages_goal[i_jg]
    let joltage_buttons = create_joltage_buttons(joltages_goal, buttons);
    let mut path: Vec<u64> = PathSearchStep::new(
        buttons.into(),
        joltages_goal.into(),
        joltage_buttons,
        vec![Fixed::NotFixed; buttons.len()],
        vec![],
    )
    .to_next_path()
    .unwrap();
    // loop {
    //     let joltages = path_joltages(joltages_goal.len(), buttons, &path);
    //     if joltages == joltages_goal {
    //         return path.len();
    //     }
    //     path = next_path(buttons, joltages_sum, path);
    // }
    0
}

fn create_joltage_buttons(joltages_goal: &[u64], buttons: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let joltage_buttons: Vec<Vec<usize>> = joltages_goal
        .iter()
        .enumerate()
        .map(|(i_jg, _)| {
            buttons
                .iter()
                .enumerate()
                .filter(|(_, button)| button.contains(&i_jg))
                .map(|(i_button, _)| i_button)
                .collect::<Vec<_>>()
        })
        .collect();
    joltage_buttons
}

fn str_to_lights(s: &str) -> Vec<bool> {
    s.chars().map(|c| c == '#').collect()
}

fn str_to_button(s: &str) -> Vec<usize> {
    s.split(",")
        .map(|sub| sub.parse::<usize>().unwrap())
        .collect()
}

fn str_to_buttons(ss: VecDeque<&str>) -> Vec<Vec<usize>> {
    const PARENS: &[char] = &['(', ')'];
    ss.iter()
        .filter(|sub| !sub.is_empty())
        .map(|sub| str_to_button(sub.trim_matches(PARENS)))
        .collect()
}

fn str_to_joltages(s: &str) -> Vec<u64> {
    s.split(",")
        .map(|sub| sub.parse::<u64>().unwrap())
        .collect()
}

fn line_to_input(line: &str) -> (Vec<bool>, Vec<Vec<usize>>, Vec<u64>) {
    let mut subs: VecDeque<&str> = line.split(" ").collect();
    let lights = subs.pop_front().unwrap();
    let joltages = subs.pop_back().unwrap();
    const BRACKETS: &[char] = &['[', ']'];
    const CURLIES: &[char] = &['{', '}'];
    (
        str_to_lights(lights.trim_matches(BRACKETS)),
        str_to_buttons(subs),
        str_to_joltages(joltages.trim_matches(CURLIES)),
    )
}

fn total_from_reader(reader: impl BufRead) -> usize {
    let lines: Vec<String> = reader.lines().map(|l| l.unwrap()).collect();
    lines
        .iter()
        .map(|line| line_to_input(line))
        .enumerate()
        .inspect(|(i, l)| {
            println!("");
            print!("{i}");
        })
        .map(|(i, (objective, buttons, joltages))| shortest_path_len(&joltages, &buttons, 7))
        .sum()
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test]
    fn test() {
        let input = r#"[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
"#;
        let reader = io::BufReader::new(input.as_bytes());
        let total = total_from_reader(reader);

        assert_eq!(total, 33);
    }

    #[test_case(r#"[##..##..#.] (2,5) (0,3,5,8) (2,3,4,5,7,8,9) (0,1,2,3,4,5,7,9) (0,1,2,4,5,7,8) (1,5,8) (1,2,4,5,7,8,9) (0,1,2,3,5,7,9) (0,1,3,4,5,8,9) (0,2,3,6) (4,6,9) (0,1,2,3,4,7,8,9) (1,3,4,6,8) {70,83,90,107,83,80,36,66,79,71}"#, 
    &[vec![1, 3, 4, 7, 8, 9, 11], vec![3, 4, 5, 6, 7, 8, 11, 12], vec![0, 2, 3, 4, 6, 7, 9, 11], vec![1, 2, 3, 7, 8, 9, 11, 12], vec![2, 3, 4, 6, 8, 10, 11, 12], vec![0, 1, 2, 3, 4, 5, 6, 7, 8], vec![9, 10, 12], vec![2, 3, 4, 6, 7, 11], vec![1, 2, 4, 5, 6, 8, 11, 12], vec![2, 3, 6, 7, 8, 10, 11]], 
    &[80, 70, 66, 66, 66, 79, 66, 66, 70, 36, 36, 66, 36],  &[16, 11, 15, 0, 111, 1, 10]; "r1")]
    #[test_case(r#"[###.#...#] (1,2,3,5,7) (0,1,2,5,7,8) (1,2,3,5,6,8) (0,2,3,5,6,7) (0,1,2,3,5,8) (0) (0,4,5) (0,1,4,8) (0,1,2,3,4,5,8) {93,57,60,41,35,78,27,44,51}"#, 
    &[vec![1, 3, 4, 5, 6, 7, 8], vec![0, 1, 2, 4, 7, 8], vec![0, 1, 2, 3, 4, 8], vec![0, 2, 3, 4, 8], vec![6, 7, 8], vec![0, 1, 2, 3, 4, 6, 8], vec![2, 3], vec![0, 1, 3], vec![1, 2, 4, 7, 8]], 
    &[41, 44, 27, 27, 41, 93, 35, 35, 35],  &[8, 9, 8, 5, 3, 11, 9, 5]; "r3")]
    #[test_case(r#"[#.#.##.#.#] (0,1,6) (0,1,2,3,4,6,8) (0,7,8) (1,2,3,4,5,6,7,8,9) (1,2,4,9) (0,3,4,5,6) (0,3,5,6,7) (0,3,4,5,7,8,9) {50,25,17,39,33,30,42,27,27,13}"#, 
    &[vec![0, 1, 2, 5, 6, 7], vec![0, 1, 3, 4], vec![1, 3, 4], vec![1, 3, 5, 6, 7], vec![1, 3, 4, 5, 7], vec![3, 5, 6, 7], vec![0, 1, 3, 5, 6], vec![2, 3, 6, 7], vec![1, 2, 3, 7], vec![3, 4, 7]], 
    &[25, 17, 27, 13, 13, 30, 27, 13],  &[8, 9, 8, 5, 3, 11, 9, 5]; "r2")]
    #[test_case(r#"[..##.##.#] (2,3,5,6,8) (0,3,7) (1,4,8) (0,1,6) (3,4,5,8) (2,3,7,8) (0,2,3,8) {21,15,27,149,126,127,16,12,153}"#, 
    &[vec![1, 3, 6], vec![2, 3], vec![0, 5, 6], vec![0, 1, 4, 5, 6], vec![2, 4], vec![0, 4], vec![0, 3], vec![1, 5], vec![0, 2, 4, 5, 6]], 
    &[16, 12, 15, 15, 126, 12, 21],  &[16, 11, 15, 0, 111, 1, 10])]
    #[test_case(r#"[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}"#, 
    &[vec![4,5], vec![1,5], vec![2,3,4], vec![0,1,3]], &[7, 5, 4, 4, 3, 3], &[5, 2, 4, 0, 0, 3])]
    fn test_init(
        line: &str,
        expected_joltage_buttons: &[Vec<usize>],
        expected_maxes: &[u64],
        expected_path: &[u64],
    ) {
        let (_objective, buttons, joltages_goal) = line_to_input(line);
        let first_step = PathSearchStep::first(buttons, joltages_goal);
        assert_eq!(first_step.joltage_buttons, expected_joltage_buttons);
        assert_eq!(first_step.maxes, expected_maxes);
        let path: Vec<u64> = first_step.to_next_path().unwrap();
        assert_eq!(path, expected_path);
    }

    // #[test_case(r#"[###.#...#] (1,2,3,5,7) (0,1,2,5,7,8) (1,2,3,5,6,8) (0,2,3,5,6,7) (0,1,2,3,5,8) (0) (0,4,5) (0,1,4,8) (0,1,2,3,4,5,8) {93,57,60,41,35,78,27,44,51}"#, 8)]
    // #[test_case(r#"[#.#.##.#.#] (0,1,6) (0,1,2,3,4,6,8) (0,7,8) (1,2,3,4,5,6,7,8,9) (1,2,4,9) (0,3,4,5,6) (0,3,5,6,7) (0,3,4,5,7,8,9) {50,25,17,39,33,30,42,27,27,13}"#, 7)]
    // #[test_case(r#"[##..##..#.] (2,5) (0,3,5,8) (2,3,4,5,7,8,9) (0,1,2,3,4,5,7,9) (0,1,2,4,5,7,8) (1,5,8) (1,2,4,5,7,8,9) (0,1,2,3,5,7,9) (0,1,3,4,5,8,9) (0,2,3,6) (4,6,9) (0,1,2,3,4,7,8,9) (1,3,4,6,8) {70,83,90,107,83,80,36,66,79,71}"#, 3)]
    #[test_case(r#"[..##.##.#] (2,3,5,6,8) (0,3,7) (1,4,8) (0,1,6) (3,4,5,8) (2,3,7,8) (0,2,3,8) {21,15,27,149,126,127,16,12,153}"#, 1)]
    fn test_shortest_path_len(line: &str, expected: usize) {
        let (objective, buttons, joltages) = line_to_input(line);
        assert_eq!(shortest_path_len(&joltages, &buttons, 100), expected);
    }

    #[test_case(vec![0,0,0,1,8,0], vec![vec![3], vec![2], vec![1,3], vec![2,3], vec![0,2],  vec![0,1]], 19 , &[0,0,0,2,0,7])]
    #[test_case(vec![0,0,0,1,0,8], vec![vec![3], vec![2], vec![1,3], vec![2,3], vec![0,2],  vec![0,1]], 19 , &[0,0,0,1,1,7])]
    #[test_case(vec![0,0,0,0,9,0], vec![vec![3], vec![2], vec![1,3], vec![2,3], vec![0,2],  vec![0,1]], 19 , &[0,0,0,1,0,8])]
    #[test_case(vec![0,0,0,0,1,8], vec![vec![3], vec![2], vec![1,3], vec![2,3], vec![0,2],  vec![0,1]], 19 , &[0,0,0,0,2,7])]
    #[test_case(vec![0,0,0,0,0,9], vec![vec![3], vec![2], vec![1,3], vec![2,3], vec![0,2],  vec![0,1]], 19 , &[0,0,0,0,1,8])]
    fn test_next_path(
        path: Vec<u64>,
        buttons: Vec<Vec<usize>>,
        joltages_sum: u64,
        expected: &[u64],
    ) {
        assert_eq!(next_path(&buttons, joltages_sum, path), expected);
    }

    #[test_case(r#"[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}"#, vec![false,true,true, false], vec![vec![3], vec![1,3], vec![2], vec![2,3], vec![0,2],  vec![0,1]], vec![3,5,4,7])]
    fn test_line(line: &str, lights: Vec<bool>, buttons: Vec<Vec<usize>>, joltages: Vec<u64>) {
        //let re = Regex::new(RE).unwrap();
        assert_eq!(line_to_input(line), (lights, buttons, joltages));
    }
}

// a  (2,3,5,6,8)
// b  (0,3,7)
// c  (1,4,8)
// d  (0,1,6)
// e  (3,4,5,8)
// f  (2,3,7,8)
// g  (0,2,3,8)

// {21,15,27,149,126,127,16,12,153}

// b + d + g = 21               (0)
// c + d = 15                   (1)
// a + f + g = 27               (2)
// a + b + e + f + g = 149      (3)
// c + e = 126                  (4)
// a + e = 127                  (5)
// a + d = 16                   (6)
// b + f = 12                   (7)
// a + e + f + g = 153          (8)
