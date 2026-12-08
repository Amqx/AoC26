aoc26::main!(8);

fn parse(input: &str) -> (&str, usize, usize) {
    let mut lines = input.trim_ascii().lines();
    let seed = lines.next().unwrap().split_at(6).1;
    let start: usize = lines.next().unwrap().split_at(16).1.parse().unwrap();
    let length: usize = lines.next().unwrap().split_at(17).1.parse().unwrap();
    (seed, start, length)
}

fn char_at(seed: &[u8], mut p: usize) -> u8 {
    let len = seed.len();

    // each step appends `step` characters
    // that means step n occupies len + (n-1)n/2 + 1 through to len + n(n+1)/2
    // find p such that it lands within len + n(n+1)/2 to find which nth block we're in
    while p > len {
        let m = p - len;
        // smallest n with n(n+1)/2 >= m
        // n^2 + n - 2m = 0
        // n = (-1 + sqrt(1 + 8m)) / 2
        let mut n = (((1 + 8 * m) as f64).sqrt() as usize - 1) / 2;

        // make sure n(n+1)/2 >= m
        if n * (n + 1) / 2 < m {
            n += 1;
        }

        // find the position of p within this step n
        let k = p - (len + (n - 1) * n / 2);

        // the kth character in the block is copied from the `2n - k`'th position in the prev block
        p = 2 * n - k;
    }
    seed[p - 1]
}

fn part1(input: &str) -> String {
    let (seed, pw_start, pw_len) = parse(input);

    let seed = seed.as_bytes();
    (pw_start..pw_start + pw_len)
        .map(|p| char_at(seed, p) as char)
        .collect()
}

fn part2(input: &str) -> String {
    let (seed, mut pw_start, pw_len) = parse(input);
    const START_INCREASE: usize = 100_000_000_000_000;
    pw_start += START_INCREASE;

    let seed = seed.as_bytes();
    (pw_start..pw_start + pw_len)
        .map(|p| char_at(seed, p) as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
