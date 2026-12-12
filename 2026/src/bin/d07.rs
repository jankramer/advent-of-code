use aoc26::matrix::Matrix;
use std::collections::BTreeMap;

type Point = (i64, i64);

fn run(input: &str) -> (Option<Point>, Option<Point>) {
    let mut unknowns = BTreeMap::new();
    let (mut eqx, mut eqy, mut indices) = (vec![], vec![], vec![]);

    for l in input.lines() {
        let (id, def) = l.split_once(" is ").unwrap();

        let mut idx = [None; 3];
        idx[0] = Some(add_unknown(&mut unknowns, id));

        if let Some((x, y)) = def.strip_prefix("at ").and_then(|s| s.split_once(',')) {
            eqx.push([1., 0., 0., x.parse().unwrap()]);
            eqy.push([1., 0., 0., y.parse().unwrap()]);
            indices.push(idx);

            continue;
        }

        if let Some(((dx, dy), from)) = def
            .split_once(" from ")
            .map(|(dxy, from)| (dxy.split_once(',').unwrap(), from))
        {
            idx[1] = Some(add_unknown(&mut unknowns, from));
            eqx.push([1., -1., 0., dx.parse().unwrap()]);
            eqy.push([1., -1., 0., dy.parse().unwrap()]);
            indices.push(idx);

            continue;
        }

        if let Some((a, b)) = def
            .strip_prefix("between ")
            .and_then(|s| s.split_once(" and "))
        {
            idx[1] = Some(add_unknown(&mut unknowns, a));
            idx[2] = Some(add_unknown(&mut unknowns, b));
            eqx.push([1., -0.5, -0.5, 0.]);
            eqy.push([1., -0.5, -0.5, 0.]);
            indices.push(idx);

            continue;
        }
    }

    let cols = unknowns.len() + 1;
    let rows = eqx.len();

    let (mut xs, mut ys) = (vec![0.; rows * cols], vec![0.; rows * cols]);
    for r in 0..rows {
        for (i, c) in indices[r].into_iter().enumerate() {
            if let Some(c) = c {
                xs[c + r * cols] = eqx[r][i];
                ys[c + r * cols] = eqy[r][i];
            }
        }
        xs[(r + 1) * cols - 1] = eqx[r][3];
        ys[(r + 1) * cols - 1] = eqy[r][3];
    }

    let (x, y) = (Matrix::solve(rows, cols, xs), Matrix::solve(rows, cols, ys));

    let get = |key: &str| {
        unknowns
            .get(key)
            .map(|idx| (x[*idx].unwrap() as i64, y[*idx].unwrap() as i64))
    };

    (get("SHOVEL"), get("X"))
}

fn add_unknown<'a>(map: &mut BTreeMap<&'a str, usize>, id: &'a str) -> usize {
    let current_length = map.len();
    *map.entry(id).or_insert(current_length)
}

fn main() {
    assert_eq!(run(EX), (Some((10185, 13797)), None));
    assert_eq!(run(IN), (Some((10353, 11370)), Some((12465, 15292))));
    aoc26::print(run(IN));
    aoc26::bench(|| run(IN));
}

const EX: &str = include_str!("inputs/d07.ex");
const IN: &str = include_str!("inputs/d07.in");
