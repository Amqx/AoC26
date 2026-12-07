use std::collections::HashMap;

aoc26::main!(7);

const EPS: f64 = 1e-9;

// A is at (x, y) -> store as 1*A = (x, y)
// B is dx,dy from A -> store as 1*B - 1*A = (dx, dy)
// A is between B and C -> store as 2*A - 1*B - 1*C = (0, 0)
// A is the midpoint of B and C, so (B + C) / 2 = A, 2A - B - B = 0
struct Equation<'a> {
    coefs: HashMap<&'a str, f64>,
    rhs: (f64, f64),
}

impl<'a> Equation<'a> {
    fn new(terms: &[(&'a str, f64)], rhs: (f64, f64)) -> Self {
        let mut eq = Self {
            coefs: HashMap::new(),
            rhs,
        };
        for &(var, coef) in terms {
            eq.add_term(var, coef);
        }
        eq
    }

    fn add_term(&mut self, var: &'a str, coef: f64) {
        let c = self.coefs.entry(var).or_insert(0.0);
        *c += coef;
        if c.abs() < EPS {
            self.coefs.remove(var);
        }
    }

    /// `self += k * other`
    fn add_scaled(&mut self, k: f64, other: &Self) {
        for (&var, &coef) in &other.coefs {
            self.add_term(var, k * coef);
        }
        self.rhs.0 += k * other.rhs.0;
        self.rhs.1 += k * other.rhs.1;
    }
}

fn parse_pair(s: &str) -> (f64, f64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse(input: &str) -> Vec<Equation<'_>> {
    input
        .trim_ascii()
        .lines()
        .map(|line| {
            let (name, rest) = line.split_once(" is ").unwrap();
            if let Some(loc) = rest.strip_prefix("at ") {
                // A is at (x, y) -> store as 1*A = (x, y)
                Equation::new(&[(name, 1.0)], parse_pair(loc))
            } else if let Some(others) = rest.strip_prefix("between ") {
                // A is between B and C -> store as 2*A - 1*B - 1*C = (0, 0)
                let (a, b) = others.split_once(" and ").unwrap();
                Equation::new(&[(name, 2.0), (a, -1.0), (b, -1.0)], (0.0, 0.0))
            } else {
                // A is dx,dy from B -> store as 1*A - 1*B = (dx, dy)
                let (delta, base) = rest.split_once(" from ").unwrap();
                Equation::new(&[(name, 1.0), (base, -1.0)], parse_pair(delta))
            }
        })
        .collect()
}

fn solve(equations: Vec<Equation<'_>>) -> HashMap<&str, (i64, i64)> {
    let mut pivots: HashMap<&str, Equation> = HashMap::new();

    for mut eq in equations {
        let known: Vec<_> = eq
            .coefs
            .iter()
            .filter(|(v, _)| pivots.contains_key(*v))
            .map(|(&v, &c)| (v, c))
            .collect();
        for (var, coef) in known {
            eq.add_scaled(-coef, &pivots[var]);
        }

        let Some((&pivot, &coef)) = eq.coefs.iter().next() else {
            continue;
        };
        let mut row = Equation::new(&[], (0.0, 0.0));
        row.add_scaled(1.0 / coef, &eq);

        for other in pivots.values_mut() {
            if let Some(&k) = other.coefs.get(pivot) {
                other.add_scaled(-k, &row);
            }
        }
        pivots.insert(pivot, row);
    }

    pivots
        .into_iter()
        .filter(|(_, eq)| eq.coefs.len() == 1)
        .map(|(var, eq)| (var, (eq.rhs.0.round() as i64, eq.rhs.1.round() as i64)))
        .collect()
}

fn solve_for(input: &str, target: &str) -> String {
    match solve(parse(input)).get(target) {
        Some((x, y)) => format!("{x},{y}"),
        None => format!("{target} cannot be resolved"),
    }
}

fn part1(input: &str) -> String {
    solve_for(input, "SHOVEL")
}

fn part2(input: &str) -> String {
    solve_for(input, "X")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }

    #[test]
    #[ignore]
    fn test_part2() {
        // No additional test for part 2
        // assert_eq!(part2(EXAMPLE), 0);
    }
}
