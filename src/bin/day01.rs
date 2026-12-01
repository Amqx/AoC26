aoc26::main!(1);

fn by_frequency(input: &str) -> [u64; 1000] {
    let mut counts: [u64; 1000] = [0; 1000];
    for line in input.lines() {
        counts[line.parse::<usize>().unwrap()] += 1;
    }
    counts
}

fn part1(input: &str) -> u64 {
    let freq = by_frequency(input);
    let mut idx: Vec<usize> = (0..1000).collect();
    idx.select_nth_unstable_by(2, |&a, &b| freq[b].cmp(&freq[a]));

    [idx[0] as u64, idx[1] as u64, idx[2] as u64]
        .into_iter()
        .product()
}

fn part2(input: &str) -> u64 {
    let freq = by_frequency(input);
    let mut idx: Vec<usize> = (0..1000).filter(|&i| freq[i] > 0).collect();
    idx.select_nth_unstable_by_key(2, |&i| freq[i]);

    [idx[0] as u64, idx[1] as u64, idx[2] as u64]
        .into_iter()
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
