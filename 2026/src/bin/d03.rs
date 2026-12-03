use std::collections::{BTreeSet, HashSet};

fn run(input: &str) -> (usize, usize) {
    let mut points: HashSet<(i64, i64)> = HashSet::new();
    let height = input.lines().count() as i64;
    let width = input.lines().next().unwrap().len() as i64;

    for (r, l) in input.lines().enumerate() {
        for (c, x) in l.chars().enumerate() {
            if x == '#' {
                points.insert((r as i64, c as i64));
            }
        }
    }

    let mut squares = HashSet::new();
    for p1 in &points {
        let mut d = 1;
        while p1.0 + d <= height && p1.1 <= width {
            let p2 = (p1.0, p1.1 + d);
            let p3 = (p1.0 + d, p1.1 + d);
            let p4 = (p1.0 + d, p1.1);

            if points.contains(&p2) && points.contains(&p3) && points.contains(&p4) {
                squares.insert((p1, p3));
            }

            d += 1;
        }
    }

    let mut rotated_squares = HashSet::new();
    for p1 in &points {
        for p2 in &points {
            let dr = p2.0 - p1.0;
            let dc = p2.1 - p1.1;

            if dr <= 0 || dc <= 0 {
                continue;
            }

            let p3 = (p2.0 + dc, p2.1 - dr);
            let p4 = (p3.0 - dr, p3.1 - dc);

            if points.contains(&p1) && points.contains(&p2) && points.contains(&p3) && points.contains(&p4) {
                rotated_squares.insert((p1, p2, p3, p4));
            }
        }
    }

    (squares.len(), squares.len() + rotated_squares.len())
}

fn main() {
    assert_eq!((349, 1862), run(IN));

    aoc26::print(run(IN));
    aoc26::bench(|| run(IN));
}

const IN: &str = include_str!("inputs/d03.in");
