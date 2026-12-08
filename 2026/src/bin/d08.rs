const MAGIC_NUMBER: usize = 166;

fn run(input: &str) -> (String, String) {
    let lines = input
        .lines()
        .map(|l| l.split_once(": ").unwrap())
        .collect::<Vec<_>>();

    let seed = lines[0].1;
    let start_p1 = lines[1].1.parse::<usize>().unwrap();
    let length = lines[2].1.parse::<usize>().unwrap();

    let mut pw = seed.to_string();
    let mut buffer = "".to_string();

    for i in 0..MAGIC_NUMBER {
        buffer.clear();
        buffer.extend(pw[i..=i + i].chars());
        pw.extend(buffer.chars().rev());
    }

    let (mut p1, mut p2) = (String::with_capacity(length), String::with_capacity(length));
    let start_p2 = start_p1 + 100000000000000;

    for i in 0..length {
        p1 += pwchar(&pw, seed.len(), start_p1 + i - 1);
        p2 += pwchar(&pw, seed.len(), start_p2 + i - 1);
    }

    (p1, p2)
}

fn pwchar(base: &str, length: usize, n: usize) -> &str {
    if n < base.len() {
        return &base[n..=n];
    }

    let iter = iteration(n, length);
    let offset = offset(n, length);
    let prev_idx = iter * 2 - offset;

    pwchar(base, length, prev_idx)
}

fn iteration(n: usize, length: usize) -> usize {
    if n < length {
        return 0;
    }

    (((n - length) * 8 + 1).isqrt() - 1) / 2
}

fn offset(n: usize, length: usize) -> usize {
    if n < length {
        return n;
    }

    let i = iteration(n, length) + 1;
    n - (5 + (i * i - i) / 2)
}

fn main() {
    assert_eq!(run(EX), ("dceacbed".to_string(), "edebcaac".to_string()));
    assert_eq!(
        run(IN),
        (
            "mdjtkvmdqwdjwvmd".to_string(),
            "wtkvvwjdqwtkdmvw".to_string()
        )
    );

    aoc26::print(run(IN));
    aoc26::bench(|| run(IN));
}

const EX: &str = include_str!("inputs/d08.ex");
const IN: &str = include_str!("inputs/d08.in");
