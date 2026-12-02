aoc26::main!(2);

#[inline]
fn to_val(c: u8) -> u8 {
    const LUT: [u8; 256] = {
        let mut t = [0u8; 256];
        t[b'r' as usize] = 0;
        t[b'o' as usize] = 1;
        t[b'y' as usize] = 2;
        t[b'g' as usize] = 3;
        t[b'b' as usize] = 4;
        t[b'v' as usize] = 5;
        t
    };
    LUT[c as usize]
}

#[inline]
fn dist(start: i32, end: i32) -> u64 {
    if start == end {
        return 6;
    }
    if start > end {
        (6 - (start - end)) as u64
    } else {
        (end - start) as u64
    }
}

fn part1(input: &str) -> u64 {
    let mut distance: u64 = 0;
    let mut curr = to_val(b'r');
    for c in input.trim().bytes().map(|b| to_val(b)) {
        distance += dist(curr as i32, c as i32);
        curr = c;
    }
    distance
}

fn part2(input: &str) -> u64 {
    let bytes = input.trim_ascii_end().as_bytes();
    let len = bytes.len() as u64;

    let mut min = 6u8;
    for &b in bytes {
        if b == b'o' {
            return 6 * bytes.len() as u64 - 5;
        }
        let v = to_val(b);
        if v != 0 && v < min {
            min = v;
        }
    }
    if min == 6 {
        6 * len
    } else {
        6 * (len - 1) + min as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1p1() {
        assert_eq!(part1("obbvb"), 16);
    }

    #[test]
    fn test_part1p2() {
        assert_eq!(part1("roygbv"), 11);
    }

    #[test]
    fn test_part1p3() {
        assert_eq!(part1("roygbv\n"), 11);
    }

    #[test]
    fn test_part1p4() {
        assert_eq!(part1("vbgyor"), 30);
    }

    #[test]
    fn test_part1p5() {
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2p1() {
        assert_eq!(part2("rybryb"), 32);
    }

    #[test]
    fn test_part2p2() {
        assert_eq!(part2("vrvbvg"), 33);
    }

    #[test]
    fn test_part2p3() {
        assert_eq!(part2("groovyyoyo"), 55);
    }

    #[test]
    fn test_part2p4() {
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
