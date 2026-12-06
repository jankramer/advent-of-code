use std::collections::{HashMap, HashSet};

fn run(input: &str) -> (usize, String) {
    let mut g: HashMap<usize, HashSet<usize>> = Default::default();

    let mut remaining: HashSet<usize> = Default::default();

    for l in input.lines() {
        let (id, nbs) = l.split_once('-').unwrap();
        let id = id.parse::<usize>().unwrap();
        let nbs = nbs
            .split(',')
            .map(|s| s.parse::<usize>().unwrap())
            .collect::<Vec<_>>();

        for nb in nbs {
            g.entry(id).or_default().insert(nb);
            g.entry(nb).or_default().insert(id);
            remaining.insert(nb);
        }

        remaining.insert(id);
    }

    let (&corner, mut nbs) = g.iter().find(|(id, nbs)| nbs.len() == 2).unwrap();
    let mut current = *nbs.iter().next().unwrap();
    let mut grid = vec![corner, current];

    loop {
        if let Some(next) = g[&current]
            .iter()
            .find(|&x| x != &grid[grid.len() - 2] && g[x].len() == 3)
        {
            grid.push(*next);
            current = *next;
        } else {
            grid.push(
                *g[&current]
                    .iter()
                    .find(|&x| x != &grid[grid.len() - 2] && g[x].len() == 2)
                    .unwrap(),
            );
            break;
        }
    }

    let mut seen = HashSet::from_iter(grid.iter().copied());
    let size = grid.len();

    for row in 1..size {
        for col in 0..size {
            let top_nb = grid[(row - 1) * size + col];
            let current = *g[&top_nb].difference(&seen).next().unwrap();
            seen.insert(current);
            grid.push(current);
        }
    }

    let coords = |p: usize| ((p % size) as i64, (p / size) as i64);
    for flipped in [false, true] {
        for rotations in 0..4 {
            let mut new_grid = grid.clone();

            if flipped {
                new_grid = flip(&new_grid, size);
            }

            for i in 0..rotations {
                new_grid = rotate(&new_grid, size);
            }

            let pos_1 = new_grid.iter().position(|x| *x == 1).map(coords).unwrap();
            let pos_2 = new_grid.iter().position(|x| *x == 2).map(coords).unwrap();
            let pos_3 = new_grid.iter().position(|x| *x == 3).map(coords).unwrap();
            let pos_2026 = new_grid
                .iter()
                .position(|&x| x == 2026)
                .map(coords)
                .unwrap();

            let delta_1_2 = (pos_2.0 - pos_1.0, pos_2.1 - pos_1.1);
            let delta_1_3 = (pos_3.0 - pos_1.0, pos_3.1 - pos_1.1);
            let delta_2_3 = (pos_3.0 - pos_2.0, pos_3.1 - pos_2.1);

            if delta_1_2 == (29 - 47, 59 - 30)
                && delta_1_3 == (56 - 47, 35 - 30)
                && delta_2_3 == (56 - 29, 35 - 59)
            {
                return (
                    grid[grid.len() / 2],
                    format!(
                        "{:?}",
                        (pos_2026.0 + (47 - pos_1.0), pos_2026.1 + (30 - pos_1.1))
                    ),
                );
            }
        }
    }

    unreachable!();
}

fn flip(grid: &Vec<usize>, size: usize) -> Vec<usize> {
    let mut new_grid = vec![];
    for y in 0..size {
        for x in 0..size {
            new_grid.push(grid[y * size + (size - x) - 1]);
        }
    }

    new_grid
}

fn rotate(grid: &Vec<usize>, size: usize) -> Vec<usize> {
    let mut new_grid = vec![];
    for y in 0..size {
        for x in 0..size {
            new_grid.push(grid[size * (size - x - 1) + y]);
        }
    }

    new_grid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flip() {
        let grid = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        assert_eq!(
            flip(&grid, 4),
            vec![3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8, 15, 14, 13, 12]
        );
    }

    #[test]
    fn test_rotate() {
        let grid = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        assert_eq!(
            rotate(&grid, 4),
            vec![12, 8, 4, 0, 13, 9, 5, 1, 14, 10, 6, 2, 15, 11, 7, 3]
        );
    }
}

fn main() {
    aoc26::print(run(IN));
    aoc26::bench(|| run(IN));
}

const IN: &str = include_str!("inputs/d06.in");
