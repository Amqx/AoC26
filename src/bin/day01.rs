aoc26::main!(1);

fn by_frequency(input: &str) -> [u32; 1000] {
    let mut counts = [0u32; 1000];
    let mut n = 0usize;
    let mut in_num = false;
    for &b in input.as_bytes() {
        if b.is_ascii_digit() {
            n = n * 10 + (b - b'0') as usize;
            in_num = true;
        } else if in_num {
            counts[n] += 1;
            n = 0;
            in_num = false;
        }
    }
    if in_num {
        counts[n] += 1;
    }
    counts
}

fn part1(input: &str) -> u64 {
    let frequencies = by_frequency(input);

    // (num, freq)
    let mut top = [(1001usize, 0u32); 3];

    for (n, &freq) in frequencies.iter().enumerate() {
        if freq > top[2].1 {
            top[2] = (n, freq);
            if top[2].1 > top[1].1 {
                top.swap(1, 2);
            }
            if top[1].1 > top[0].1 {
                top.swap(0, 1);
            }
        }
    }

    top.into_iter().map(|(i, _)| i as u64).product()
}

fn part2(input: &str) -> u64 {
    let frequencies = by_frequency(input);

    // (num, freq)
    let mut top = [(1001usize, 3000u32); 3];

    for (n, &freq) in frequencies.iter().enumerate() {
        if freq != 0 && freq < top[2].1 {
            top[2] = (n, freq);
            if top[2].1 < top[1].1 {
                top.swap(1, 2);
            }
            if top[1].1 < top[0].1 {
                top.swap(0, 1);
            }
        }
    }

    top.into_iter().map(|(i, _)| i as u64).product()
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
