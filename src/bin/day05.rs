aoc26::main!(5);

enum Op {
    Append { value: u64, shift: u64 },
    Mul(u64),
    Div(u64),
    Replace { from: u8, to: u8 },
    Oct,
    Backspace,
}

impl Op {
    fn parse(s: &str) -> Self {
        if s == "oct" {
            Op::Oct
        } else if s == "bksp" {
            Op::Backspace
        } else if let Some((from, to)) = s.split_once("->") {
            let digit = |s: &str| s.as_bytes()[0] - b'0';
            Op::Replace {
                from: digit(from),
                to: digit(to),
            }
        } else if let Some(a) = s.strip_prefix('*') {
            Op::Mul(a.parse().unwrap())
        } else if let Some(a) = s.strip_prefix('/') {
            Op::Div(a.parse().unwrap())
        } else {
            Op::Append {
                value: s.parse().unwrap(),
                shift: 10u64.pow(s.len() as u32),
            }
        }
    }

    fn apply(&self, n: u64) -> u64 {
        match self {
            Op::Append { value, shift } => n * shift + value,
            Op::Mul(a) => n * a,
            Op::Div(a) => n / a,
            Op::Replace { from, to } => replace_digits(n, *from, *to),
            Op::Oct => octal(n),
            Op::Backspace => n / 10,
        }
    }
}

fn replace_digits(mut n: u64, from: u8, to: u8) -> u64 {
    let mut out = 0;
    let mut place = 1;
    loop {
        let d = (n % 10) as u8;
        let d = if d == from { to } else { d };
        out += u64::from(d) * place;
        n /= 10;
        if n == 0 {
            return out;
        }
        place *= 10;
    }
}

fn octal(n: u64) -> u64 {
    if n < 8 { n } else { octal(n / 8) * 10 + n % 8 }
}

fn parse_operations(input: &str) -> Vec<Op> {
    input
        .split_whitespace()
        .map(|tok| Op::parse(tok.trim_start_matches('[').trim_end_matches(']')))
        .collect()
}

fn part1(input: &str) -> u64 {
    const STEPS: usize = 3;
    let ops = parse_operations(input);

    let mut seen = vec![false; 1001];
    seen[0] = true;

    let mut sum = 0;
    let mut frontier = vec![0u64];
    let mut next = Vec::new();

    for _ in 0..STEPS {
        for &value in &frontier {
            for op in &ops {
                let result = op.apply(value);
                if !seen[result as usize] {
                    seen[result as usize] = true;
                    sum += result;
                    next.push(result);
                }
            }
        }
        std::mem::swap(&mut frontier, &mut next);
        next.clear();
    }

    sum
}

fn part2(input: &str) -> u64 {
    const LIMIT: u64 = 9999;
    let ops = parse_operations(input);

    let mut seen = [false; LIMIT as usize + 1];
    seen[0] = true;
    let mut pending = vec![0u64];

    while let Some(value) = pending.pop() {
        for op in &ops {
            let result = op.apply(value);
            if result <= LIMIT && !seen[result as usize] {
                seen[result as usize] = true;
                pending.push(result);
            }
        }
    }

    (0..=LIMIT).filter(|&n| seen[n as usize]).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
