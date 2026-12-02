aoc26::main!(2);

#[inline]
fn to_val(c: u8) -> i32 {
    const LUT: [i32; 256] = {
        let mut t = [0i32; 256];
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
        distance += dist(curr, c);
        curr = c;
    }
    distance
}

fn part2(input: &str) -> u64 {
    // we want a count of all the waypoints we have in our input first
    let mut waypoints: [u64; 6] = [0; 6];
    input
        .trim()
        .bytes()
        .for_each(|b| waypoints[to_val(b) as usize] += 1);

    // we start on r, so use up all our r's first
    let mut curr: i32 = to_val(b'r');
    let mut distance: u64 = 0;
    distance += 6 * waypoints[0];

    // the next best color is the one before the current
    for i in (1i32..6).rev() {
        if waypoints[i as usize] == 0 {
            continue;
        }
        distance += 6 * (waypoints[i as usize] - 1) + dist(curr, i);
        curr = i;
    }

    distance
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
