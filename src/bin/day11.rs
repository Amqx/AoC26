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

struct InverseMachine {
    nums: Vec<i64>,
}

impl InverseMachine {
    fn new(num: i64) -> Self {
        Self { nums: vec![num] }
    }

    fn run_instruction(&mut self, line: &str) {
        // each instruction will replace nums
        // if nums contains a conditional it will double nums
        // if it doesn't, it just runs the instruction

        // strip 'acc = '
        let line = line[6..].trim_ascii();

        let (expr, cond) = match line.split_once(" if ") {
            Some((expr, cond)) => (expr, Some(cond)),
            None => (line, None),
        };

        // before = a * after + b
        let (a, b) = if let Some(l) = expr.strip_prefix("acc + ") {
            // after = before + n  =>  before = after - n
            let n: i64 = l.trim().parse().unwrap();
            (1, -n)
        } else if let Some(l) = expr.strip_suffix(" - acc") {
            // after = n - before  =>  before = n - after
            let n: i64 = l.trim().parse().unwrap();
            (-1, n)
        } else {
            panic!("Unknown expression! {:?}", expr);
        };

        let Some(cond) = cond else {
            for x in &mut self.nums {
                *x = a * *x + b;
            }
            return;
        };

        let val: i64 = cond[6..].trim().parse().unwrap();
        let check = match cond.as_bytes()[4] {
            b'>' => i64::gt,
            b'<' => i64::lt,
            op => panic!("Unknown operation! {:?}", op as char),
        };
        let cond_holds = |x: i64| check(&x, &val);

        self.nums = self
            .nums
            .iter()
            .flat_map(|&curr| {
                let mut out = Vec::with_capacity(2);

                // branch 1: instruction fires, so the before value must satisfy the condition
                let activated = a * curr + b;
                if cond_holds(activated) {
                    out.push(activated);
                }

                // branch 2: it didn't fire, so the value is unchanged and must fail the condition
                if !cond_holds(curr) {
                    out.push(curr);
                }

                out
            })
            .collect();
    }
}

fn part2(input: &str) -> usize {
    let mut m = InverseMachine::new(2026);

    for line in input.lines().rev() {
        m.run_instruction(line);
    }

    m.nums.len()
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
