use std::collections::HashSet;

aoc26::main!(5);

enum Op {
    Append { value: u64, shift: u64 },
    Mul(u64),
    Div(u64),
    Replace(String, String),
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
            Op::Replace(from.to_string(), to.to_string())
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
            Op::Replace(from, to) => n.to_string().replace(from, to).parse().unwrap_or(0),
            Op::Oct => format!("{n:o}").parse().unwrap(),
            Op::Backspace => n / 10,
        }
    }
}

fn parse_operations(input: &str) -> Vec<Op> {
    input
        .split(']')
        .map(|tok| {
            tok.chars()
                .filter(|&c| c != '[' && !c.is_whitespace())
                .collect::<String>()
        })
        .filter(|tok| !tok.is_empty())
        .map(|tok| Op::parse(&tok))
        .collect()
}

fn part1(input: &str) -> u64 {
    let ops = parse_operations(input);

    let mut seen = HashSet::from([0u64]);
    let mut frontier = vec![0u64];

    for _ in 0..3 {
        let mut next = Vec::new();
        for &value in &frontier {
            for op in &ops {
                let result = op.apply(value);
                if seen.insert(result) {
                    next.push(result);
                }
            }
        }
        frontier = next;
    }

    seen.iter().sum()
}

fn part2(input: &str) -> u64 {
    const LIMIT: u64 = 9999;
    let ops = parse_operations(input);

    let mut seen = HashSet::from([0u64]);
    let mut pending = vec![0u64];

    while let Some(value) = pending.pop() {
        for op in &ops {
            let result = op.apply(value);
            if result <= LIMIT && seen.insert(result) {
                pending.push(result);
            }
        }
    }

    seen.iter().sum()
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
