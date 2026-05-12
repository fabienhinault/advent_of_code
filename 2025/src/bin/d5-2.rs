use itertools::Itertools;
use min_max::max;
use min_max::min;
use std::ops::Range;
use std::{
    fs,
    io::{self, BufRead},
};

// https://www.reddit.com/r/adventofcode/comments/1pf91m6/comment/nsl05uf/
fn insert_to_optimized_ranges_nsl05uf(
    mut acc: Vec<Range<u64>>,
    elt: &Range<u64>,
) -> Vec<Range<u64>> {
    acc.retain(|r| r.start <= elt.start || r.end >= elt.end);
    let prev = acc
        .iter()
        .enumerate()
        .filter(|(_, r)| r.start <= elt.start)
        .max_by_key(|(_, r)| r.start);
    let next = acc
        .iter()
        .enumerate()
        .filter(|(_, r)| r.end >= elt.end)
        .min_by_key(|(_, r)| r.end);
    if let Some((i_prev, _prev)) = prev {
        if let Some((i_next, _next)) = next {
            if i_prev == i_next {
                return acc;
            }
        }
    }
    acc.insert(
        prev.map(|(i_p, _p)| i_p).unwrap_or(0),
        max(prev.map(|(_i_p, p)| p.end).unwrap_or(0), elt.start)
            ..min(next.map(|(_i_n, n)| n.start).unwrap_or(u64::MAX), elt.end),
    );
    acc
}

// ranges in acc are sorted by start and disjoint (and therefore alse sorted by end)
fn insert_to_optimized_ranges(mut acc: Vec<Range<u64>>, elt: &Range<u64>) -> Vec<Range<u64>> {
    acc.retain(|r| r.start <= elt.start || r.end >= elt.end);
    let prev = acc
        .iter()
        .enumerate()
        .filter(|(_, r)| r.start <= elt.start)
        .max_by_key(|(_, r)| r.start);
    let next = acc
        .iter()
        .enumerate()
        .filter(|(_, r)| r.end >= elt.end)
        .min_by_key(|(_, r)| r.end);
    match prev {
        Some((i_prev, prev)) => match next {
            Some((i_next, next)) => {
                if prev.end + 1 < elt.start {
                    if next.start > elt.end + 1 {
                        acc.insert(i_prev + 1, elt.clone());
                    } else {
                        acc[i_next].start = elt.start;
                    }
                } else {
                    if next.start > elt.end + 1 {
                        acc[i_prev].end = elt.end;
                    } else {
                        acc[i_prev].end = next.end;
                        if i_prev != i_next {
                            acc.remove(i_next);
                        }
                    }
                }
            }
            None => {
                if prev.end < elt.start {
                    acc.push(elt.clone());
                } else {
                    acc[i_prev].end = elt.end;
                }
            }
        },
        None => match next {
            Some((i_next, next)) => {
                if next.start > elt.end + 1 {
                    acc.insert(0, elt.clone());
                } else {
                    acc[i_next].start = elt.start;
                }
            }
            None => {
                acc.push(elt.clone());
            }
        },
    }
    assert!(acc.iter().tuple_windows().all(|(r, s)| r.end < s.start));
    acc
}

fn main() {
    let reader = io::BufReader::new(fs::File::open("input/d5").unwrap());
    let total = total_from_reader(reader);

    println!("{total}");
}

fn total_from_reader(reader: impl BufRead) -> u64 {
    let lines: Vec<String> = reader
        .lines()
        .map(|l| l.unwrap().trim().to_owned())
        .collect();
    let separator_position = lines.iter().find_position(|l| **l == "").unwrap().0;
    let mut ranges: Vec<Range<u64>> = (&lines)[..separator_position]
        .iter()
        .map(|l| {
            let mut parts = l.split("-");
            parts.next().unwrap().parse::<u64>().unwrap()
                ..parts.next().unwrap().parse::<u64>().unwrap() + 1
        })
        .collect();
    ranges.sort_by_key(|r| r.start);
    let mut ranges_clone = ranges.clone();
    ranges_clone.sort_by_key(|r| r.end);
    let max_ranges_raw = ranges
        .iter()
        .map(|r| r.clone().max().unwrap())
        .max()
        .unwrap();
    let min_ranges_raw = ranges
        .iter()
        .map(|r| r.clone().min().unwrap())
        .min()
        .unwrap();
    println!("{min_ranges_raw}");
    println!("{max_ranges_raw}");
    let optimized_ranges = ranges.iter().fold(vec![], insert_to_optimized_ranges);
    ranges.reverse();
    let optimized_ranges3 = ranges_clone.iter().fold(vec![], insert_to_optimized_ranges);
    let optimized_ranges2 = ranges_clone.iter().fold(vec![], insert_to_optimized_ranges);
    assert_eq!(optimized_ranges, optimized_ranges2);
    assert_eq!(optimized_ranges, optimized_ranges3);
    println!("{:?}", optimized_ranges);
    let max_ranges = optimized_ranges
        .iter()
        .map(|r| r.clone().max().unwrap())
        .max()
        .unwrap();
    let min_ranges = optimized_ranges
        .iter()
        .map(|r| r.clone().min().unwrap())
        .min()
        .unwrap();
    println!("{min_ranges}");
    println!("{max_ranges}");
    let range = ranges.iter().find(|r| {
        !optimized_ranges
            .iter()
            .any(|opti| opti.start <= r.start && r.end <= opti.end)
    });
    assert!(range.is_none());
    let total: u64 = optimized_ranges.iter().map(|r| r.end - r.start).sum();
    total
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test]
    fn test_insert() {
        let mut acc = vec![(60u64..61)];
        let elt = 50u64..61;
        acc = insert_to_optimized_ranges(acc, &elt);
        assert!(!acc.is_empty());
        assert_eq!(
            vec![(60u64..61)],
            insert_to_optimized_ranges(vec![], &(60u64..61))
        );
        assert_eq!(
            vec![(60u64..70)],
            insert_to_optimized_ranges(vec![(60u64..61)], &(60u64..70))
        );
        assert_eq!(
            vec![(60u64..70)],
            insert_to_optimized_ranges(vec![(60u64..61)], &(62u64..70))
        );
    }

    #[test_case(vec![(60u64..61)], 62u64..70, vec![(60u64..61), (62u64..70)])]
    #[test_case(vec![(60u64..61)], 61u64..70, vec![(60u64..70)])]
    #[test_case(vec![(60u64..61)], 60u64..61, vec![(60u64..61)])]
    #[test_case(vec![(60u64..71)], 60u64..69, vec![(60u64..71)])]
    #[test_case(vec![(60u64..71)], 61u64..69, vec![(60u64..71)])]
    #[test_case(vec![(60u64..71)], 68u64..71, vec![(60u64..71)])]
    #[test_case(vec![(60u64..71)], 68u64..70, vec![(60u64..71)])]
    #[test_case(vec![(60u64..61)], 63u64..70, vec![(60u64..61), 63u64..70])]
    #[test_case(vec![(60u64..61)], 50u64..58, vec![(50u64..58), 60u64..61])]
    #[test_case(vec![(60u64..61)], 50u64..59, vec![(50u64..61)])]
    #[test_case(vec![(50u64..51), (70u64..71)], 60u64..61, vec![(50u64..51), 60u64..61, (70u64..71)])]
    #[test_case(vec![(50u64..51), (70u64..71)], 52u64..61, vec![(50u64..61), (70u64..71)])]
    #[test_case(vec![(50u64..51), (70u64..71)], 51u64..61, vec![(50u64..61), (70u64..71)])]
    #[test_case(vec![(50u64..51), (70u64..71)], 60u64..69, vec![(50u64..51), (60u64..71)])]
    #[test_case(vec![(50u64..51), (70u64..71)], 60u64..70, vec![(50u64..51), (60u64..71)])]
    #[test_case(vec![(50u64..51), (70u64..71)], 52u64..69, vec![(50u64..71)])]
    #[test_case(vec![(50u64..51), (70u64..71)], 45u64..75, vec![(45u64..75)])]
    #[test_case(vec![(50u64..51), (70u64..71)], 50u64..71, vec![(50u64..71)])]
    #[test_case(vec![(50u64..53), (70u64..73)], 51u64..71, vec![(50u64..73)])]
    #[test_case(vec![(50u64..53), (70u64..73)], 69u64..71, vec![(50u64..53), 69..73])]
    #[test_case(vec![(2u64..4), (5..7)], (1u64..9), vec![(1u64..9)])]
    fn test_case_insert(acc_before: Vec<Range<u64>>, elt: Range<u64>, acc_after: Vec<Range<u64>>) {
        assert_eq!(acc_after, insert_to_optimized_ranges(acc_before, &elt));
    }

    // #[test_case(vec![(60u64..61)], 62u64..70, vec![(60u64..70)])]
    // #[test_case(vec![(60u64..61)], 60u64..61, vec![(60u64..61)])]
    // #[test_case(vec![(60u64..71)], 60u64..69, vec![(60u64..71)])]
    // #[test_case(vec![(60u64..71)], 61u64..69, vec![(60u64..71)])]
    // #[test_case(vec![(60u64..71)], 68u64..71, vec![(60u64..71)])]
    // #[test_case(vec![(60u64..71)], 68u64..70, vec![(60u64..71)])]
    // #[test_case(vec![(60u64..61)], 63u64..70, vec![(60u64..61), 63u64..70])]
    // #[test_case(vec![(60u64..61)], 50u64..58, vec![(50u64..58), 60u64..61])]
    // #[test_case(vec![(60u64..61)], 50u64..59, vec![(50u64..61)])]
    // #[test_case(vec![(50u64..51), (70u64..71)], 60u64..61, vec![(50u64..51), 60u64..61, (70u64..71)])]
    // #[test_case(vec![(50u64..51), (70u64..71)], 52u64..61, vec![(50u64..61), (70u64..71)])]
    // #[test_case(vec![(50u64..51), (70u64..71)], 51u64..61, vec![(50u64..61), (70u64..71)])]
    // #[test_case(vec![(50u64..51), (70u64..71)], 60u64..69, vec![(50u64..51), (60u64..71)])]
    // #[test_case(vec![(50u64..51), (70u64..71)], 60u64..70, vec![(50u64..51), (60u64..71)])]
    // #[test_case(vec![(50u64..51), (70u64..71)], 52u64..69, vec![(50u64..71)])]
    // #[test_case(vec![(50u64..51), (70u64..71)], 45u64..75, vec![(45u64..75)])]
    // #[test_case(vec![(50u64..51), (70u64..71)], 50u64..71, vec![(50u64..71)])]
    // #[test_case(vec![(50u64..53), (70u64..73)], 51u64..71, vec![(50u64..73)])]
    // #[test_case(vec![(50u64..53), (70u64..73)], 69u64..71, vec![(50u64..53), 69..73])]
    // #[test_case(vec![(2u64..4), (5..7)], (1u64..9), vec![(1u64..9)])]
    // fn test_case_insert_nsl05uf(
    //     acc_before: Vec<Range<u64>>,
    //     elt: Range<u64>,
    //     acc_after: Vec<Range<u64>>,
    // ) {
    //     assert_eq!(
    //         acc_after,
    //         insert_to_optimized_ranges_nsl05uf(acc_before, &elt)
    //     );
    // }

    #[test]
    fn test() {
        let input = r#"3-5
        10-14
        16-20
        12-18
        
        1
        5
        8
        11
        17
        32"#;
        let reader = io::BufReader::new(input.as_bytes());
        let total = total_from_reader(reader);

        assert_eq!(total, 14);
    }
}
