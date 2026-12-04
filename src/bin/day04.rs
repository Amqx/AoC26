aoc26::main!(4);

#[inline]
fn conflict(a: u8, b: u8) -> bool {
    a != b'?' && b != b'?' && a != b
}

fn test_validity(size: usize, bytes: &[u8], slots: &mut Vec<u8>) -> bool {
    slots.clear();
    slots.resize(size, b'?');

    for chunk in bytes.chunks(size) {
        for (slot, &ch) in slots.iter_mut().zip(chunk) {
            if conflict(*slot, ch) {
                return false;
            }
            if *slot == b'?' {
                *slot = ch;
            }
        }
    }

    true
}

fn part1(input: &str) -> u64 {
    let mut result: u64 = 0;
    let mut slots = Vec::new();

    for line in input.trim_ascii().lines() {
        for i in 1..=line.len() {
            if test_validity(i, line.as_bytes(), &mut slots) {
                result += i as u64;
                break;
            }
        }
    }

    result
}

fn part2(input: &str) -> u64 {
    let barcode: Vec<u8> = input.trim_ascii().bytes().filter(|&b| b != b'\n').collect();
    let mut slots = Vec::with_capacity(barcode.len());

    for i in 1..=barcode.len() {
        if barcode
            .iter()
            .zip(&barcode[i..])
            .any(|(&a, &b)| conflict(a, b))
        {
            continue;
        }
        if test_validity(i, &barcode, &mut slots) {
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
