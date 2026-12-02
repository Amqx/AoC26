aoc26::main!(1);

fn by_frequency(input: &str) -> [u32; 1000] {
    let mut counts = [0u32; 1000];
    for l in input.as_bytes().chunks_exact(4) {
        let x = u32::from_le_bytes(l.try_into().unwrap());
        let n = (x & 0xf) * 100 + ((x >> 8) & 0xf) * 10 + ((x >> 16) & 0xf);
        counts[n as usize] += 1;
    }
    counts
}

fn part1(input: &str) -> u64 {
    let frequencies = by_frequency(input);

    // (num, freq)
    let mut top = [(1001usize, 0u32); 3];

    for (n, &freq) in frequencies.iter().enumerate().skip(100) {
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

    for (n, &freq) in frequencies.iter().enumerate().skip(100) {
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
057
057
055
057
076
078
057
045
043
078
043
076
043
078
057
045
057
076
043
043
076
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
