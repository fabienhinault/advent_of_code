use aoc2026::input_reader;
use futures::StreamExt;
use futures::stream::FuturesUnordered;
use itertools::Itertools;
use regex::{self, Regex};
use std::{
    collections::HashMap,
    io::BufRead,
    iter::once,
    pin::Pin,
    println,
    sync::{LazyLock, Mutex},
};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let reader = input_reader(file!());
    let solution = solve(reader).await;
    println!("{solution:?}");
}

fn capture_at(line: &str) -> Option<(String, i32, i32)> {
    let re_at = Regex::new(r#"^([A-Z]*) is at (.*),(.*)$"#).unwrap();
    re_at.captures(&line).iter().next().map(|cs| {
        (
            cs.get(1).unwrap().as_str().to_owned(),
            cs.get(2)
                .unwrap()
                .as_str()
                .replace('+', "")
                .parse()
                .unwrap(),
            cs.get(3)
                .unwrap()
                .as_str()
                .replace('+', "")
                .parse()
                .unwrap(),
        )
    })
}

fn capture_from(line: &str) -> Option<([String; 2], (i32, i32))> {
    let re_from = Regex::new(r#"^([A-Z]*) is (.*),(.*) from ([A-Z]*)$"#).unwrap();
    let line = line.to_owned();
    re_from.captures(&line).iter().next().map(|cs| {
        (
            [
                cs.get(1).unwrap().as_str().to_owned(),
                cs.get(4).unwrap().as_str().to_owned(),
            ],
            (
                cs.get(2)
                    .unwrap()
                    .as_str()
                    .replace('+', "")
                    .parse()
                    .unwrap(),
                cs.get(3)
                    .unwrap()
                    .as_str()
                    .replace('+', "")
                    .parse()
                    .unwrap(),
            ),
        )
    })
}

fn capture_between(line: &str) -> Option<[String; 3]> {
    let re_between = Regex::new(r#"^([A-Z]*) is between ([A-Z]*) and ([A-Z]*)$"#).unwrap();
    let capture_between = re_between.captures(line);
    capture_between.iter().next().map(|cs| {
        (1..=3)
            .map(|i| cs.get(i).unwrap().as_str().to_owned())
            .collect_array()
            .unwrap()
    })
}

static FUTURESS: LazyLock<
    Mutex<
        HashMap<
            String,
            FuturesUnordered<Pin<Box<dyn Future<Output = [i32; 2]> + 'static + Send + Sync>>>,
        >,
    >,
> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn push_to_futures(k: String, f: Pin<Box<dyn Future<Output = [i32; 2]> + Send + Sync>>) {
    FUTURESS
        .try_lock()
        .unwrap()
        .entry(k)
        .or_insert(FuturesUnordered::new())
        .push(f);
}

async fn get(x: &str) -> [i32; 2] {
    let mut futures = FUTURESS.try_lock().unwrap().remove(x).unwrap();
    futures.next().await.unwrap()
}

async fn solve(reader: impl BufRead) -> [i32; 2] {
    let lines = reader.lines().map(|r| r.unwrap()).collect_vec();

    for line in lines {
        if let Some(([a, b], (x, y))) = capture_from(&line) {
            push_to_futures(
                a.to_owned(),
                Box::pin({
                    let b = b.clone();
                    async move {
                        let [bx, by] = get(&b).await;
                        [bx + x, by + y]
                    }
                }),
            );
            push_to_futures(
                b.to_owned(),
                Box::pin(async move {
                    let [ax, ay] = get(&a).await;
                    [ax - x, ay - y]
                }),
            );
        } else if let Some([a, b, c]) = capture_between(&line) {
            push_to_futures(
                a.to_owned(),
                Box::pin({
                    let b = b.clone();
                    let c = c.clone();
                    async move {
                        let [cx, cy] = get(&c).await;
                        let [bx, by] = get(&b).await;
                        [(bx + cx) / 2, (by + cy) / 2]
                    }
                }),
            );
            push_to_futures(
                b.to_owned(),
                Box::pin({
                    let a = a.clone();
                    let c = c.clone();
                    async move {
                        let [ax, ay] = get(&a).await;
                        let [cx, cy] = get(&c).await;
                        [2 * ax - cx, 2 * ay - cy]
                    }
                }),
            );
            push_to_futures(
                b.to_owned(),
                Box::pin({
                    async move {
                        let [ax, ay] = get(&a).await;
                        let [bx, by] = get(&b).await;
                        [2 * ax - bx, 2 * ay - by]
                    }
                }),
            );
        } else if let Some((a, x, y)) = capture_at(&line) {
            FUTURESS.try_lock().unwrap().insert(
                a,
                FuturesUnordered::from_iter(once(Box::pin(async move { [x, y] }) as _)),
            );
        }
    }
    dbg!(&FUTURESS.try_lock().unwrap());
    get("X").await
}

#[cfg(test)]
mod test {
    use super::*;
    use std::{assert_eq, io};
    use test_case::test_case;

    // #[test]
    // fn test_example() {
    //     line!(A is at 10606,13707);
    //     line!(B is 17,-161 from A);
    //     line!(C is -91,60 from D);
    //     line!(E is at 10379,13888);
    //     line!(SHOVEL is between F and C);
    //     line!(F is at 9960,13817);
    //     line!(D is between E and B);
    //     assert_eq!(SHOVEL(), [10185, 13797]);
    // }

    async fn solve_example(input: &str) -> [i32; 2] {
        solve(io::BufReader::new(input.as_bytes())).await
    }

    #[tokio::test]
    async fn test_example() {
        let input = "SHOVEL is at 10185,13797
B is 17,-161 from X
C is -91,60 from D
E is at 10379,13888
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!(solve_example(input).await, [10606, 13707]);
    }

    #[test]
    fn test_scope() {
        fn f() -> i32 {
            1
        }
        {
            fn g() -> i32 {
                f()
            }
            fn f() -> i32 {
                2
            }
            assert_eq!(g(), 2);
        }
    }

    #[test]
    fn test_rule() {
        macro_rules! echo {
            ($A:ident) => {
                println!("{}", "$A");
            };
        }
        echo!(x);
    }

    #[test]
    fn test_capture_between() {
        assert_eq!(
            capture_between("SHOVEL is between F and C"),
            Some(["SHOVEL".to_owned(), "F".to_owned(), "C".to_owned()])
        );
    }
}
