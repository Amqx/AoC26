use std::collections::HashMap;

aoc26::main!(11);

// computer simulation
// we start with acc = N, where N is some number
// it takes instructions:
// acc = acc + M -> acc += M
// acc = X - acc -> acc = (-acc) + X
// instructions can also be modified:
// ... if acc < K -> instruction only runs if acc < K
// ... if acc > K -> instruction only runs if acc > K

// part 1:
// find output if N = 2026

struct Machine {
    num: i64,
}

impl Machine {
    fn new(num: i64) -> Self {
        Self { num }
    }

    fn parse_condition<'a>(&mut self, line: &'a str) -> Option<&'a str> {
        let Some((expr, cond)) = line.split_once(" if ") else {
            return Some(line);
        };

        let val: i64 = cond[6..].trim().parse().unwrap();
        let check = match cond.as_bytes()[4] {
            b'>' => self.num > val,
            b'<' => self.num < val,
            op => panic!("Unknown operation! {:?}", op as char),
        };

        check.then_some(expr)
    }

    fn run_instruction(&mut self, line: &str) {
        // acc = acc + X if acc </> N
        // acc = X - acc if acc </> N

        // strip 'acc = '
        let line = line[6..].trim_ascii();

        // check then strip the condition if present
        let Some(line) = self.parse_condition(line) else {
            return;
        };

        // run the instruction
        // we have acc + X or X - acc
        if let Some(l) = line.strip_prefix("acc + ") {
            self.num += l.parse::<i64>().unwrap()
        } else {
            let n = line.strip_suffix(" - acc").unwrap().parse::<i64>().unwrap();
            self.num = n - self.num;
        }
    }
}

fn part1(input: &str) -> i64 {
    let mut m = Machine::new(2026);

    for line in input.lines() {
        m.run_instruction(line);
    }

    m.num
}

struct RangeMachine {
    ranges: HashMap<(i64, i64), u64>,
}

impl RangeMachine {
    const INFINITY: i64 = i64::MAX / 4;

    fn new() -> Self {
        Self {
            ranges: HashMap::from([((-Self::INFINITY, Self::INFINITY), 1)]),
        }
    }

    fn run_instruction(&mut self, line: &str) {
        // strip 'acc = '
        let line = line[6..].trim_ascii();

        let (expr, cond) = match line.split_once(" if ") {
            Some((expr, cond)) => (expr, Some(cond)),
            None => (line, None),
        };

        // apply the instruction to a whole range
        let (sign, n) = if let Some(n) = expr.strip_prefix("acc + ") {
            (1, n)
        } else if let Some(n) = expr.strip_suffix(" - acc") {
            (-1, n)
        } else {
            panic!("Unknown expression! {expr:?}");
        };
        let n: i64 = n.trim().parse().unwrap();
        let apply = |lo: i64, hi: i64| {
            let (a, b) = (sign * lo + n, sign * hi + n);
            (a.min(b), a.max(b))
        };

        // which acc values does the condition actually go off for?
        // if we don't have a condition => all values
        // acc < N => (INF, N - 1]
        // acc > N => [N + 1, INF)
        let (f_lo, f_hi) = match cond {
            None => (-Self::INFINITY / 2, Self::INFINITY / 2),
            Some(cond) => {
                let (op, val) = cond
                    .strip_prefix("acc ")
                    .and_then(|c| c.split_once(' '))
                    .expect("bad condition");
                let val: i64 = val.trim().parse().unwrap();
                match op {
                    "<" => (i64::MIN / 2, val - 1),
                    ">" => (val + 1, i64::MAX / 2),
                    _ => panic!("Unknown operation! {op:?}"),
                }
            }
        };

        let mut next: HashMap<(i64, i64), u64> = HashMap::with_capacity(self.ranges.len() * 2);
        let mut add = |(lo, hi): (i64, i64), count: u64| {
            if lo <= hi {
                *next.entry((lo, hi)).or_default() += count;
            }
        };

        for (&(lo, hi), &count) in &self.ranges {
            // if any part is in the window we apply it
            let (a, b) = (lo.max(f_lo), hi.min(f_hi));
            if a <= b {
                add(apply(a, b), count);
            }

            // parts below/above the window don't get changed
            add((lo, hi.min(f_lo - 1)), count);
            add((lo.max(f_hi + 1), hi), count);
        }

        self.ranges = next;
    }

    fn count_containing(&self, target: i64) -> u64 {
        self.ranges
            .iter()
            .filter(|&(&(lo, hi), _)| lo <= target && target <= hi)
            .map(|(_, &count)| count)
            .sum()
    }
}

fn part2(input: &str) -> u64 {
    let mut m = RangeMachine::new();

    for line in input.lines() {
        m.run_instruction(line);
    }

    m.count_containing(2026)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 40);
    }
}
