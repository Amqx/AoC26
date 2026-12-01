use std::collections::HashMap;

aoc26::main!(1);

fn by_frequency(input: &str) -> Vec<(u64, usize)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        *counts.entry(line.parse().unwrap()).or_default() += 1;
    }
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort_unstable_by_key(|&(_, count)| count);
    pairs
}

fn part1(input: &str) -> u64 {
    by_frequency(input)
        .iter()
        .rev()
        .take(3)
        .map(|&(n, _)| n)
        .product()
}

fn part2(input: &str) -> u64 {
    by_frequency(input)
        .iter()
        .take(3)
        .map(|&(n, _)| n)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
