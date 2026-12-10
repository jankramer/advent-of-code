use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

fn main() {
    assert_eq!(run(EX), (48384, 11424));
    aoc26::print(run(IN));
    aoc26::bench(|| run(IN));
}

fn run(input: &str) -> (usize, usize) {
    let (mut p1, mut p2) = (1, 1);

    let grids = input
        .split("\n\n")
        .map(|str| {
            str.lines()
                .enumerate()
                .flat_map(|(r, l)| {
                    l.as_bytes()
                        .iter()
                        .enumerate()
                        .map(move |(c, b)| ((r as i32, c as i32), *b))
                })
                .collect::<HashMap<_, _>>()
        })
        .collect::<Vec<_>>();

    for grid in &grids {
        let mut robots = grid
            .iter()
            .filter_map(|(p, &x)| (x == b'@').then_some(*p))
            .collect::<Vec<_>>();
        robots.sort_unstable();

        let mut shelters = grid
            .iter()
            .filter_map(|(p, &x)| (x == b'S').then_some(*p))
            .collect::<Vec<_>>();
        shelters.sort_unstable();


        let mut region_total = 0;
        for (robot, shelter) in robots.into_iter().zip(shelters) {
            region_total += part_1(grid, robot, shelter).unwrap();
        }

        p1 *= region_total;
    }

    for grid in &grids {
        let mut robots = grid
            .iter()
            .filter_map(|(p, &x)| (x == b'@').then_some(*p))
            .collect::<Vec<_>>();
        robots.sort_unstable();
        let mut shelters = grid
            .iter()
            .filter_map(|(p, &x)| (x == b'S').then_some(*p))
            .collect::<Vec<_>>();
        shelters.sort_unstable();

        p2 *= part_2(grid, robots, shelters).unwrap();
    }

    (p1, p2)
}

#[derive(Debug, Eq, PartialEq, Clone, Hash)]
struct State {
    f: usize,
    g: usize,
    positions: Vec<(i32, i32)>,
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.cmp(&self.f).then(other.g.cmp(&self.g))
    }
}

fn part_1(grid: &HashMap<(i32, i32), u8>, start: (i32, i32), finish: (i32, i32)) -> Option<usize> {
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, 0)]);

    while let Some((robot, dist)) = queue.pop_front() {
        for nb in NB4.map(|nb| (robot.0 + nb.0, robot.1 + nb.1)) {
            if nb == finish {
                return Some(dist + 1);
            }

            if !grid.get(&nb).is_some_and(|&x| x == b'.') {
                continue;
            }

            if seen.insert(nb) {
                queue.push_back((nb, dist + 1));
            }
        }
    }

    None
}

fn part_2(
    grid: &HashMap<(i32, i32), u8>,
    starts: Vec<(i32, i32)>,
    finishes: Vec<(i32, i32)>,
) -> Option<usize> {
    let dist_fn = |positions: &[(i32, i32)]| {
        positions
            .iter()
            .enumerate()
            .map(|(idx, (r, c))| {
                (r.abs_diff(finishes[idx].0) + c.abs_diff(finishes[idx].1)) as usize
            })
            .max()
            .unwrap()
    };

    let initial_state = State {
        f: dist_fn(&starts),
        g: 0,
        positions: starts.clone(),
    };

    let mut distances: HashMap<Vec<(i32, i32)>, usize> = HashMap::new();
    distances.insert(starts, initial_state.f);

    let mut queue = BinaryHeap::new();
    queue.push(initial_state);

    while let Some(State { f, g, positions }) = queue.pop() {
        if distances.get(&positions).is_some_and(|&old_f| f > old_f) {
            continue;
        }

        for nb in NB4 {
            let new_positions = positions
                .clone()
                .into_iter()
                .map(|r| {
                    let new_pos = (r.0 + nb.0, r.1 + nb.1);
                    match grid.get(&new_pos).is_some_and(|&x| x != b'#') {
                        true => new_pos,
                        false => r,
                    }
                })
                .collect::<Vec<_>>();

            let new_h = dist_fn(&new_positions);
            let new_g = g + 1;
            let new_f = new_g + new_h;

            if new_positions == finishes {
                return Some(new_f);
            }

            if distances
                .get(&new_positions)
                .is_none_or(|&old_f| old_f > new_f)
            {
                distances.insert(new_positions.clone(), new_f);
                queue.push(State {
                    f: new_f,
                    g: new_g,
                    positions: new_positions,
                });
            }
        }
    }

    None
}

const NB4: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

const EX: &str = include_str!("inputs/d10.ex");
const IN: &str = include_str!("inputs/d10.in");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run() {
        assert_eq!((48384, 11424), run(EX));
    }
}
