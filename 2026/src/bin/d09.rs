use std::cmp::Ordering;
use std::collections::{HashSet, VecDeque};
use std::fmt::{Display, Formatter};

const EX0: &str = include_str!("inputs/d09.ex0");
const EX1: &str = include_str!("inputs/d09.ex1");
const EX2: &str = include_str!("inputs/d09.ex2");
const IN: &str = include_str!("inputs/d09.in");

const TRACES: [u8; 6] = *b"|-F7LJ";

fn main() {
    assert_eq!((50104, 50104), run(EX0));
    assert_eq!((290521, 662985), run(EX1));
    assert_eq!((1853455, 2663193), run(EX2));

    aoc26::print(run(IN));
}

fn run(input: &str) -> (usize, usize) {
    let mut grid_p1 = Grid::from_string(input);
    grid_p1.repair();

    let p1 = grid_p1.print_time();

    let mut queue = VecDeque::new();
    queue.push_front(grid_p1);

    let mut i = 0;
    while let Some(grid) = queue.pop_front() {
        if grid.remaining == 0 {
            return (p1, grid.print_time());
        }

        for new_grid in grid.fork() {
            queue.push_front(new_grid);
        }

        i += 1;
        if i % 1000 == 0 {
            println!("{i}: {}", grid.remaining);
        }
    }

    unreachable!()
}

#[derive(Clone, Eq, PartialEq)]
struct Grid {
    data: Vec<u8>,
    width: usize,
    height: usize,
    remaining: usize,
}

impl Ord for Grid {
    fn cmp(&self, other: &Self) -> Ordering {
        other.remaining.cmp(&self.remaining)
    }
}

impl PartialOrd for Grid {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Grid {
    fn from_string(s: &str) -> Self {
        let width = s.lines().next().unwrap().len();
        let height = s.lines().count();
        let data = s
            .lines()
            .flat_map(|l| l.as_bytes())
            .copied()
            .collect::<Vec<u8>>();

        let remaining = data.iter().filter(|&&b| b == b'.').count();

        Grid {
            data,
            width,
            height,
            remaining,
        }
    }

    fn is_blocked(&self, idx: usize) -> bool {
        let r = idx % self.width;
        let c = idx / self.width;

        self.data
            .iter()
            .skip(c)
            .step_by(self.width)
            .try_fold((0, 0), |(l, r), b| match b {
                b'.' => Err("nope"),
                b'-' => Ok((l + 1, r + 1)),
                b'7' | b'J' => Ok((l + 1, r)),
                b'F' | b'L' => Ok((l, r + 1)),
                _ => Ok((l, r)),
            })
            .map(|(l, r)| l % 2 == 1 || r % 2 == 1)
            .unwrap_or(false)
            || self
                .data
                .iter()
                .skip(r * self.width)
                .take(self.width)
                .try_fold((0, 0), |(u, d), b| match b {
                    b'.' => Err("nope"),
                    b'|' => Ok((u + 1, d + 1)),
                    b'7' | b'F' => Ok((u + 1, d)),
                    b'J' | b'L' => Ok((u, d + 1)),
                    _ => Ok((u, d)),
                })
                .map(|(l, r)| l % 2 == 1 || r % 2 == 1)
                .unwrap_or(false)
    }

    fn first_unknown(&self) -> Option<usize> {
        self.data.iter().position(|&x| x == b'.')
    }

    fn is_valid(&self) -> bool {
        let mut remaining = self
            .data
            .iter()
            .enumerate()
            .filter_map(|(i, &x)| TRACES.contains(&x).then_some(i))
            .collect::<HashSet<_>>();

        let mut cycles = 0;
        while !remaining.is_empty() {
            let first = *remaining.iter().next().unwrap();
            let mut current_idx = first;
            let mut current_dir = match self.data[current_idx] {
                b'-' => Dir::Right,
                b'7' => Dir::Right,
                b'F' => Dir::Left,
                b'L' => Dir::Left,
                b'|' => Dir::Down,
                b'J' => Dir::Down,
                _ => unreachable!(),
            };

            loop {
                remaining.remove(&current_idx);
                let Some(next_dir) = current_dir.next(self.data[current_idx]) else {
                    break;
                };
                let next_idx = self.nb_idx(current_idx, next_dir).unwrap();

                if next_idx == first {
                    cycles += 1;
                    break; // cycle
                }

                if !TRACES.contains(&self.data[next_idx]) || !remaining.contains(&next_idx) {
                    break;
                }

                current_idx = next_idx;
                current_dir = next_dir;
            }
        }

        cycles <= 1
    }

    fn fork(&self) -> impl Iterator<Item = Grid> {
        let Some(idx) = self.first_unknown() else {
            println!("{}", self.remaining);
            self.print_highlighted(0);
            panic!();
        };

        TRACES
            .into_iter()
            .filter(move |&x| self.can_place(idx, x))
            .filter_map(move |x| {
                let mut new_grid = self.clone();
                new_grid.data[idx] = x;
                new_grid.remaining -= 1;

                if new_grid.is_blocked(idx) {
                    return None;
                }

                for idx in new_grid.repair() {
                    if new_grid.is_blocked(idx) {
                        return None;
                    }
                }

                new_grid.is_valid().then_some(new_grid)
            })
    }

    fn repair(&mut self) -> Vec<usize> {
        let mut repaired_idx = vec![];
        loop {
            let new_repaired = self.repair_pass();
            let done = new_repaired.is_empty();
            repaired_idx.extend(new_repaired);

            if done {
                break;
            }
        }

        repaired_idx
    }

    fn repair_pass(&mut self) -> Vec<usize> {
        let mut repaired = vec![];
        for i in 0..self.data.len() {
            if self.data[i] != b'.' {
                continue;
            }

            if self.repair_cell(i).is_some() {
                repaired.push(i);
            }
        }

        self.remaining -= repaired.len();

        repaired
    }

    fn repair_cell(&mut self, idx: usize) -> Option<u8> {
        debug_assert!(self.data[idx] == b'.');

        let mut trace = None;

        for x in TRACES {
            if self.can_place(idx, x) {
                if trace.is_none() {
                    trace = Some(x);
                } else {
                    return None;
                }
            }
        }

        if let Some(x) = trace {
            self.data[idx] = x;

            return Some(self.data[idx]);
        }
        None
    }

    fn can_place(&self, idx: usize, candidate: u8) -> bool {
        if !outbound(candidate).all(|dir| {
            self.nb(idx, dir)
                .is_some_and(|nb| inbound(nb).any(|nb_dir| dir == nb_dir))
        }) {
            return false;
        }

        Dir::all()
            .filter_map(|dir| self.nb(idx, dir).map(|nb| (nb, dir)))
            .all(|(nb, dir)| {
                outbound(nb)
                    .find(|nb_dir| *nb_dir == dir.invert())
                    .is_none_or(|dir| inbound(candidate).any(|d| d == dir))
            })
    }

    fn nb(&self, idx: usize, dir: Dir) -> Option<u8> {
        self.nb_idx(idx, dir).map(|idx| self.data[idx])
    }

    fn nb_idx(&self, idx: usize, dir: Dir) -> Option<usize> {
        match dir {
            Dir::Up => (idx >= self.width).then(|| idx - self.width),
            Dir::Left => (!idx.is_multiple_of(self.width)).then(|| idx - 1),
            Dir::Right => ((idx % self.width) < (self.width - 1)).then(|| idx + 1),
            Dir::Down => (idx / self.width < (self.height - 1)).then(|| idx + self.width),
        }
    }

    fn print_time(&self) -> usize {
        self.data
            .iter()
            .enumerate()
            .map(|(idx, b)| {
                let (x, y) = (idx % self.width, idx / self.width);
                let position_factor = 1 + y + 1000 * x;

                position_factor
                    * (match b {
                        b'|' => 2,
                        b'-' => 3,
                        b'F' => 5,
                        b'7' => 7,
                        b'L' => 11,
                        b'J' => 13,
                        _ => 0,
                    })
            })
            .sum()
    }

    fn print_highlighted(&self, idx: usize) {
        for r in 0..self.data.len() / self.width {
            if r == idx / self.width {
                print!(
                    "{}",
                    str::from_utf8(&self.data[r * self.width..idx]).unwrap()
                );
                print!(
                    "\x1b[1;31m{}\x1b[0m",
                    str::from_utf8(&self.data[idx..=idx]).unwrap(),
                );
                println!(
                    "{}",
                    str::from_utf8(&self.data[idx + 1..(r + 1) * self.width]).unwrap()
                );
            } else {
                println!(
                    "{}",
                    str::from_utf8(&self.data[r * self.width..(r + 1) * self.width]).unwrap()
                );
            }
        }

        println!();
    }
}

fn outbound(a: u8) -> impl Iterator<Item = Dir> {
    match a {
        b'|' => [Dir::Up, Dir::Down].iter(),
        b'-' => [Dir::Left, Dir::Right].iter(),
        b'F' => [Dir::Right, Dir::Down].iter(),
        b'7' => [Dir::Left, Dir::Down].iter(),
        b'L' => [Dir::Up, Dir::Right].iter(),
        b'J' => [Dir::Up, Dir::Left].iter(),
        _ => [].iter(),
    }
    .copied()
}

fn inbound(a: u8) -> impl Iterator<Item = Dir> {
    match a {
        b'|' => [Dir::Up, Dir::Down].iter(),
        b'-' => [Dir::Left, Dir::Right].iter(),
        b'F' => [Dir::Left, Dir::Up].iter(),
        b'7' => [Dir::Right, Dir::Up].iter(),
        b'L' => [Dir::Left, Dir::Down].iter(),
        b'J' => [Dir::Down, Dir::Right].iter(),
        b'.' => [Dir::Up, Dir::Left, Dir::Down, Dir::Right].iter(),
        _ => [].iter(),
    }
    .copied()
}

impl Display for Grid {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for r in 0..self.data.len() / self.width {
            writeln!(f, "{}", unsafe {
                str::from_utf8_unchecked(&self.data[r * self.width..(r + 1) * self.width])
            })?;
        }

        Ok(())
    }
}

#[derive(Clone, Copy, Ord, PartialOrd, Eq, PartialEq, Debug, Hash)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn all() -> impl Iterator<Item = Dir> {
        [Dir::Up, Dir::Down, Dir::Left, Dir::Right].into_iter()
    }

    fn invert(&self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }

    pub fn next(&self, trace: u8) -> Option<Dir> {
        match (self, trace) {
            (Dir::Down, b'|') => Some(Dir::Down),
            (Dir::Up, b'|') => Some(Dir::Up),
            (Dir::Right, b'-') => Some(Dir::Right),
            (Dir::Left, b'-') => Some(Dir::Left),
            (Dir::Left, b'F') => Some(Dir::Down),
            (Dir::Up, b'F') => Some(Dir::Right),
            (Dir::Right, b'7') => Some(Dir::Down),
            (Dir::Up, b'7') => Some(Dir::Left),
            (Dir::Down, b'L') => Some(Dir::Right),
            (Dir::Left, b'L') => Some(Dir::Up),
            (Dir::Down, b'J') => Some(Dir::Left),
            (Dir::Right, b'J') => Some(Dir::Up),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run() {
        assert_eq!((1853455, 2663193), run(EX2));
        // assert_eq!((7917708420, 0), run(IN));
    }

    #[test]
    fn test_repair_cell() {
        let mut grid = Grid::from_string(EX1);
        assert_eq!(grid.repair_cell(0), Some(b'F'));
        assert_eq!(grid.repair_cell(2), Some(b'7'));
        assert_eq!(grid.repair_cell(1), Some(b'-'));
    }

    #[test]
    fn test_print_time() {
        assert_eq!(50104, Grid::from_string(EX0).print_time());
    }

    #[test]
    fn test_can_place() {
        let grid = Grid::from_string(EX1);
        assert_eq!(grid.can_place(0, b'F'), true);
        assert_eq!(grid.can_place(0, b'7'), false);
        assert_eq!(grid.can_place(0, b'|'), false);
        assert_eq!(grid.can_place(0, b'-'), false);
        assert_eq!(grid.can_place(0, b'L'), false);
        assert_eq!(grid.can_place(0, b'J'), false);

        assert_eq!(grid.can_place(2, b'7'), true);
        assert_eq!(grid.can_place(2, b'F'), false);
        assert_eq!(grid.can_place(2, b'|'), false);
        assert_eq!(grid.can_place(2, b'-'), false);
        assert_eq!(grid.can_place(2, b'L'), false);
        assert_eq!(grid.can_place(2, b'J'), false);

        assert_eq!(grid.can_place(1, b'-'), true);
        assert_eq!(grid.can_place(1, b'F'), true);
        assert_eq!(grid.can_place(1, b'7'), true);
        assert_eq!(grid.can_place(1, b'|'), false);
        assert_eq!(grid.can_place(1, b'L'), false);
        assert_eq!(grid.can_place(1, b'J'), false);
    }

    #[test]
    fn test_valid() {
        let mut grid = Grid::from_string(EX1);
        grid.repair();
        assert_eq!(grid.is_valid(), true);

        let grid = Grid::from_string(EX0);
        assert_eq!(grid.is_valid(), true);

        let grid = Grid::from_string(
            r#"F7F7
LJLJ
"#,
        );
        assert_eq!(grid.is_valid(), false);
    }
}
