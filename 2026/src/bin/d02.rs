use std::collections::{HashMap, HashSet};

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn run(input: &str) -> (usize, usize) {
    let (mut p1, mut p2) = (0, 0);

    let input = input
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect::<Vec<_>>();

    let mut distances: HashMap<char, HashMap<char, usize>> = COLORS
        .iter()
        .enumerate()
        .map(|(a_idx, &a)| {
            (
                a,
                COLORS
                    .iter()
                    .enumerate()
                    .map(move |(b_idx, &b)| (b, (b_idx + 5 - a_idx) % 6 + 1))
                    .collect(),
            )
        })
        .collect();

    let mut current = 'r';
    for instr in &input {
        p1 += distances[&current][instr];
        current = *instr;
    }

    let mut counts: HashMap<char, usize> =
        input.iter().copied().fold(HashMap::new(), |mut counts, c| {
            *counts.entry(c).or_default() += 1;
            counts
        });

    let mut current = 'r';
    while counts.iter().any(|x| x.1 > &0) {
        let (next_color, dist_to_next) = distances[&current]
            .iter()
            .filter(|x| counts.get(x.0).copied().unwrap_or_default() > 0)
            .max_by_key(|x| x.1)
            .unwrap();

        *counts.get_mut(next_color).unwrap() -= 1;

        p2 += dist_to_next;
        current = *next_color;
    }

    (p1, p2)
}

fn main() {
    assert_eq!((16, 32), run("rybryb"));
    assert_eq!((21, 33), run("vrvbvg"));
    assert_eq!((23, 103), run("roygbvroygbvroygbv"));

    assert_eq!((3559, 5833), run(IN));

    aoc26::print(run(IN));
    aoc26::bench(|| run(IN));
}

const IN: &str = include_str!("inputs/d02.in");
