use std::collections::HashMap;

fn run(input: &str) -> (usize, usize) {
    let mut xs: HashMap<usize, usize> = HashMap::with_capacity(1000);

    for l in input.lines() {
        *xs.entry(l.parse().unwrap()).or_default() += 1;
    }

    let mut xs = xs.into_iter().collect::<Vec<_>>();
    xs.sort_by(|(_, a), (_, b)| a.cmp(b));

    (
        xs.iter().rev().take(3).map(|(k, _)| k).product(),
        xs.iter().take(3).map(|(k, _)| k).product(),
    )
}

fn main() {
    assert_eq!((186276, 193050), run(EX));
    assert_eq!((66505852, 192262290), run(IN));

    aoc26::print(run(IN));
    aoc26::bench(|| run(IN));
}

const EX: &str = include_str!("inputs/d01.ex");
const IN: &str = include_str!("inputs/d01.in");
