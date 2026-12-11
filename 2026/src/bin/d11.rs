use std::ops::Sub;

const EX: &str = include_str!("inputs/d11.ex");
const IN: &str = include_str!("inputs/d11.in");

fn main() {
    assert_eq!((3545, 40), run(EX));
    aoc26::print(run(IN));
    aoc26::bench(|| run(IN));
}

fn run(input: &str) -> (i64, i64) {
    let instructions = input.lines().map(Instr::from_str).collect::<Vec<_>>();

    (part_1(&instructions), part_2(instructions))
}

fn part_1(instructions: &[Instr]) -> i64 {
    let mut acc = 2026;
    for instr in instructions {
        if instr.cond.is_some_and(|cond| !cond.matches(acc)) {
            continue;
        }

        match instr.expr {
            Expr::Plus(p) => acc += p,
            Expr::MinusAcc(p) => acc = p - acc,
        }
    }

    acc
}

fn part_2(mut instructions: Vec<Instr>) -> i64 {
    let mut inputs = vec![Range::new(2026, 2026)];
    instructions.reverse();
    for instr in instructions.into_iter() {
        let mut new_inputs = vec![];
        for input in inputs {
            let new_input = match instr.expr {
                Expr::Plus(x) => input - x,
                Expr::MinusAcc(x) => x - input,
            };

            match instr.cond {
                Some(cond) => {
                    if let Some(matching_range) = cond.matching_range(input) {
                        new_inputs.extend(input.diff(matching_range).iter().flatten());
                    } else {
                        new_inputs.push(input)
                    }

                    if let Some(x) = cond.matching_range(new_input) {
                        new_inputs.push(x);
                    }
                }
                None => {
                    new_inputs.push(new_input);
                }
            }
        }

        inputs = merge_ranges(new_inputs);
    }

    inputs.iter().map(|r| r.len()).sum()
}

fn merge_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort_unstable();
    let mut new_ranges = vec![ranges[0]];
    for range in ranges.into_iter().skip(1) {
        if let Some(rest) = new_ranges.last_mut().unwrap().merge(range) {
            new_ranges.push(rest);
        }
    }

    new_ranges
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Ord, PartialOrd, Hash)]
struct Range {
    min: i64,
    max: i64,
}

impl Range {
    fn new(min: i64, max: i64) -> Self {
        assert!(min <= max, "invalid range {min}..={max}");
        Self { min, max }
    }

    fn len(self) -> i64 {
        self.max - self.min + 1
    }

    fn merge(&mut self, other: Self) -> Option<Self> {
        if self.min.max(other.min) > self.max.min(other.max) + 1 {
            return Some(other);
        }

        self.min = self.min.min(other.min);
        self.max = self.max.max(other.max);

        None
    }

    fn diff(self, other: Self) -> [Option<Self>; 2] {
        let left_min = self.min;
        let left_max = other.min - 1;
        let right_min = other.max + 1;
        let right_max = self.max;

        [
            (left_min <= left_max).then(|| Range::new(left_min, left_max)),
            (right_min <= right_max).then(|| Range::new(right_min, right_max)),
        ]
    }
}

impl Sub<i64> for Range {
    type Output = Range;

    fn sub(self, rhs: i64) -> Self::Output {
        Self {
            min: self.min - rhs,
            max: self.max - rhs,
        }
    }
}

impl Sub<Range> for i64 {
    type Output = Range;

    fn sub(self, rhs: Range) -> Self::Output {
        Self::Output {
            min: self - rhs.max,
            max: self - rhs.min,
        }
    }
}

#[derive(Debug)]
struct Instr {
    expr: Expr,
    cond: Option<Cond>,
}

impl Instr {
    fn from_str(s: &str) -> Instr {
        let tokens = s.split_whitespace().skip(2).collect::<Vec<_>>();
        let ifpos = tokens.iter().position(|&x| x == "if");

        Instr {
            expr: match tokens[1] {
                "+" => Expr::Plus(tokens[2].parse::<i64>().unwrap()),
                "-" => Expr::MinusAcc(tokens[0].parse::<i64>().unwrap()),
                _ => unreachable!("found token {}", tokens[1]),
            },
            cond: ifpos.map(|i| match tokens[i + 2] {
                "<" => Cond::Lt(tokens[i + 3].parse::<i64>().unwrap()),
                ">" => Cond::Gt(tokens[i + 3].parse::<i64>().unwrap()),
                _ => unreachable!(),
            }),
        }
    }
}

#[derive(Debug)]
enum Expr {
    Plus(i64),
    MinusAcc(i64),
}

#[derive(Debug, Clone, Copy)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn matches(&self, acc: i64) -> bool {
        match self {
            Cond::Lt(x) => acc < *x,
            Cond::Gt(x) => acc > *x,
        }
    }

    fn matching_range(&self, acc: Range) -> Option<Range> {
        match self {
            Cond::Lt(x) => {
                (acc.min < *x).then(|| Range::new(acc.min.min(*x - 1), acc.max.min(*x - 1)))
            }
            Cond::Gt(x) => {
                (acc.max > *x).then(|| Range::new(acc.min.max(*x + 1), acc.max.max(*x + 1)))
            }
        }
    }
}
