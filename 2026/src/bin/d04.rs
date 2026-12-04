fn run(input: &str) -> (usize, usize) {
    let (mut p1, mut p2) = (0, Vec::with_capacity(input.len()));

    for line in input.lines() {
        p1 += shortest_seq(line.as_bytes());
        p2.extend_from_slice(line.as_bytes());
    }

    (p1, shortest_seq(&p2))
}

fn shortest_seq(input: &[u8]) -> usize {
    'outer: for length in 1..input.len() {
        let mut seq = (&input[0..length]).iter().copied().collect::<Vec<_>>();

        for (idx, &char) in input.iter().enumerate() {
            if char == b'?' || seq[idx % length] == char {
                continue;
            }

            match seq[idx % length] {
                b'?' => seq[idx % length] = char,
                _ => continue 'outer,
            }
        }

        return length;
    }

    input.len()
}

fn main() {
    assert_eq!((16, 29), run(EX));
    assert_eq!((7823, 1803), run(IN));

    aoc26::print(run(IN));
    aoc26::bench(|| run(IN));
}

const EX: &str = include_str!("inputs/d04.ex");
const IN: &str = include_str!("inputs/d04.in");
