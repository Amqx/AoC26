aoc26::main!(4);

fn test_validity(size: usize, bytes: &[u8]) -> bool {
    let mut slots: Vec<Option<&u8>> = vec![None; size];

    for (pos, ch) in bytes.iter().enumerate() {
        // ? places no restrictions on this slot so move on
        if ch == &b'?' {
            continue;
        }

        match slots[pos % size] {
            None => slots[pos % size] = Some(ch),
            Some(exist) => {
                if exist != ch {
                    return false;
                }
            }
        }
    }

    true
}

fn part1(input: &str) -> u64 {
    let mut result: u64 = 0;

    for line in input.trim_ascii().lines() {
        for i in 1..=line.len() {
            if test_validity(i, line.as_bytes()) {
                result += i as u64;
                break;
            }
        }
    }

    result
}

fn part2(input: &str) -> u64 {
    let barcode: String = input.trim_ascii().split('\n').collect();

    for i in 1..=barcode.len() {
        if test_validity(i, barcode.as_bytes()) {
            return i as u64;
        }
    }

    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1p1() {
        const TESTS: [&str; 2] = ["??b?????", "???"];
        for test in TESTS {
            assert_eq!(part1(test), 1);
        }
    }

    #[test]
    fn test_part1p2() {
        const TEST: &str = "?rv";
        assert_eq!(part1(TEST), 2);
    }

    #[test]
    fn test_part1p3() {
        const TEST: &str = "rgbrgbrgbr";
        assert_eq!(part1(TEST), 3);
    }

    #[test]
    fn test_part1p4() {
        const TEST: &str = "??bg?v??";
        assert_eq!(part1(TEST), 4);
    }

    #[test]
    fn test_part1p5() {
        const TEST: &str = "o??v???y";
        assert_eq!(part1(TEST), 5);
    }

    #[test]
    fn test_part1p6() {
        const TEST: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(part1(TEST), 16);
    }

    #[test]
    fn test_part2() {
        const TEST: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

        assert_eq!(part2(TEST), 16);
    }
}
