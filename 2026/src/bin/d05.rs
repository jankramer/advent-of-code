fn run(input: &str) -> (usize, usize) {
    let buttons = input
        .split_whitespace()
        .map(|s| s.trim_matches(['[', ']']).as_bytes())
        .collect::<Vec<_>>();

    let mut numbers = [false; 10000];
    numbers[0] = true;

    (0..3).for_each(|_| press_buttons(&buttons, &mut numbers));
    let p1 = sum_numbers(&numbers);

    let mut p2 = p1;
    for _ in 0.. {
        press_buttons(&buttons, &mut numbers);
        let x = sum_numbers(&numbers);
        if x == p2 {
            break;
        }

        p2 = x;
    }

    (p1, p2)
}

fn sum_numbers(numbers: &[bool]) -> usize {
    numbers
        .iter()
        .enumerate()
        .map(|(i, x)| i * *x as usize)
        .sum()
}

fn press_buttons(buttons: &[&[u8]], numbers: &mut [bool; 10000]) {
    let mut new_numbers = *numbers;
    for i in 0..10000 {
        if !numbers[i] {
            continue;
        }

        for button in buttons {
            new_numbers[press_button(i, button)] = true;
        }
    }

    *numbers = new_numbers;
}

fn press_button(n: usize, button: &[u8]) -> usize {
    match button {
        [b'0'..=b'9'] => match n > 999 {
            true => n,
            false => n * 10 + (button[0] - b'0') as usize,
        },
        [b'*', b'0'..=b'9'] => {
            let next = n * (button[1] - b'0') as usize;
            if next > 9999 { n } else { next }
        }
        [b'/', b'0'..=b'9'] => n / (button[1] - b'0') as usize,
        [b'0'..=b'9', b'-', b'>', b'0'..=b'9'] => {
            replace(n, (button[0] - b'0') as usize, (button[3] - b'0') as usize)
        }
        b"oct" => {
            let next = oct(n);
            if next > 9999 { n } else { next }
        }
        b"bksp" => n / 10,
        _ => unreachable!(),
    }
}

fn replace(n: usize, a: usize, b: usize) -> usize {
    let mut new_n = 0;
    let mut remaining = n;
    let mut i = 1;

    if remaining == 0 && a == 0 {
        return b;
    }

    while remaining > 0 {
        let digit = remaining % 10;
        new_n += i * if digit == a { b } else { digit };
        remaining /= 10;

        i *= 10;
    }

    new_n
}

fn oct(n: usize) -> usize {
    (n >> 12) * 10_000
        + ((n >> 9) & 7) * 1_000
        + ((n >> 6) & 7) * 100
        + ((n >> 3) & 7) * 10
        + (n & 7)
}

fn main() {
    aoc26::print(run(IN));

    assert_eq!((4268, 35332647), run(EX));
    assert_eq!((24710, 41211994), run(IN));

    aoc26::bench(|| run(IN));
}

const EX: &str = include_str!("inputs/d05.ex");
const IN: &str = include_str!("inputs/d05.in");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oct() {
        assert_eq!(oct(0), 0);
        assert_eq!(oct(1), 1);
        assert_eq!(oct(7), 7);
        assert_eq!(oct(8), 10);
        assert_eq!(oct(100), 144);
        assert_eq!(oct(9999), 23417);
    }

    #[test]
    fn test_replace() {
        assert_eq!(replace(123, 4, 5), 123);
        assert_eq!(replace(1001, 1, 5), 5005);
    }

    #[test]
    fn test_apply() {
        assert_eq!(press_button(5, b"5"), 55);
        assert_eq!(press_button(555, b"5"), 5555);
        assert_eq!(press_button(5555, b"5"), 5555);

        assert_eq!(press_button(5555, b"bksp"), 555);
        assert_eq!(press_button(55, b"bksp"), 5);
        assert_eq!(press_button(5, b"bksp"), 0);

        assert_eq!(press_button(11, b"*5"), 55);
        assert_eq!(press_button(55, b"/5"), 11);

        assert_eq!(press_button(0, b"0->6"), 6);
        assert_eq!(press_button(5050, b"5->9"), 9090);
        assert_eq!(press_button(5050, b"0->6"), 5656);

        assert_eq!(press_button(100, b"oct"), 144);
    }
}
