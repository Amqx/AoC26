aoc26::main!(3);

use std::ops::{BitAnd, Shr};

// real input size is 141, so can just use 3 64 bit ints to contain it all
const WIDTH: usize = 3;

// least sig bits are in Row[0]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Row<const W: usize>(pub [u64; W]);

impl<const W: usize> Row<W> {
    fn count(&self) -> u64 {
        self.0.iter().map(|w| w.count_ones() as u64).sum()
    }
}

impl<const W: usize> BitAnd for Row<W> {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self {
        Row(std::array::from_fn(|i| self.0[i] & rhs.0[i]))
    }
}

impl<const W: usize> Shr<usize> for Row<W> {
    type Output = Self;

    fn shr(self, k: usize) -> Self {
        let (words, bits) = (k / 64, k % 64);
        let mut out = [0; W];

        for (i, dst) in out.iter_mut().enumerate().take(W.saturating_sub(words)) {
            let src = i + words;
            *dst = self.0[src] >> bits;

            // carry in the low bits of the next word if we have to
            if bits > 0 && src + 1 < W {
                *dst |= self.0[src + 1] << (64 - bits);
            }
        }

        Row(out)
    }
}

fn parse_grid_new<const W: usize>(input: &str) -> Vec<Row<W>> {
    input
        .trim_ascii()
        .lines()
        .map(|line| {
            let mut row = [0u64; W];
            for (col, byte) in line.bytes().enumerate() {
                // set the bit col / 64 using bitwise OR
                if byte == b'#' {
                    row[col / 64] |= 1 << (col % 64);
                }
            }
            Row(row)
        })
        .collect()
}
fn get_r_c(input: &str) -> (usize, usize) {
    let temp = input.trim_ascii();

    let r = temp.lines().count();
    let c = temp.lines().next().map(|l| l.len()).unwrap();

    (r, c)
}

fn part1(input: &str) -> u64 {
    let grid: Vec<Row<WIDTH>> = parse_grid_new(input);
    let (rows, cols) = get_r_c(input);

    let mut result = 0;

    for n in 1..=rows.min(cols) - 1 {
        for r in 0..rows - n {
            let matching_row_trees = grid[r] & grid[r + n];
            let col_positions = matching_row_trees >> n;

            let squares = matching_row_trees & col_positions;
            result += squares.count()
        }
    }

    result
}

fn part2(input: &str) -> u64 {
    let grid: Vec<Row<WIDTH>> = parse_grid_new(input);
    let (rows, _) = get_r_c(input);

    // the corners will be at
    // corner            row     col
    // top                 r     rot
    // right         r + rot       n
    // left      r + n - rot       0
    // bottom          r + n   n-rot

    let mut result = 0;
    for n in 1..rows {
        for rot in 0..n {
            for r in 0..rows - n {
                let top = grid[r] >> rot;
                let right = grid[r + rot] >> n;
                let left = grid[r + n - rot];
                let bottom = grid[r + n] >> (n - rot);

                result += (top & right & left & bottom).count()
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1p1() {
        const TESTS: [&str; 4] = [
            "#...#
.....
.....
.....
#...#
        ",
            ".#..#
.....
.....
.#..#
.....",
            ".....
.....
.##..
.##..
.....",
            "#.###
.##.#
##.##
.#.#.
.##.#",
        ];
        for test in TESTS {
            assert_eq!(part1(test), 1);
        }
    }

    #[test]
    fn test_part1p2() {
        const TESTS: [&str; 4] = [
            "#..#
.##.
.##.
#..#",
            "#...#
.....
..#.#
.....
#.#.#",
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            ".##..
.##.#
.....
#.##.
..##.",
        ];
        for test in TESTS {
            assert_eq!(part1(test), 2);
        }
    }

    #[test]
    fn test_part1p3() {
        const TESTS: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(part1(TESTS), 5);
    }

    #[test]
    fn test_part1p4() {
        const TESTS: &str = "#####
#####
#####
#####
#####";
        assert_eq!(part1(TESTS), 30);
    }

    #[test]
    fn test_part2p1() {
        const TESTS: [&str; 4] = [
            "#...#
.....
.....
.....
#...#",
            ".#...
....#
.....
#....
...#.",
            "..#..
.....
#...#
.....
..#..",
            "....#..
.......
#......
.......
......#
.......
..#....",
        ];
        for test in TESTS {
            assert_eq!(part2(test), 1);
        }
    }

    #[test]
    fn test_part2p2() {
        const TESTS: [&str; 2] = [
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        ];
        for test in TESTS {
            assert_eq!(part2(test), 6);
        }
    }

    #[test]
    fn test_part2p3() {
        const TEST: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part2(TEST), 5);
    }

    #[test]
    fn test_part2p4() {
        const TEST: &str = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(part2(TEST), 196);
    }
}
