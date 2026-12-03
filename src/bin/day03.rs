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
    for n in 1..rows.min(cols) {
        for r in 0..rows - n {
            let matching_row_trees = grid[r] & grid[r + n];
            result += (matching_row_trees & (matching_row_trees >> n)).count();
        }
    }

    result
}

// build a struct-of-array shift table for all the rows
fn shift_table<const W: usize>(grid: &[Row<W>], max_shift: usize) -> [Vec<u64>; W] {
    let len = (max_shift + 1) * grid.len();
    let mut table: [Vec<u64>; W] = std::array::from_fn(|_| Vec::with_capacity(len));
    for k in 0..=max_shift {
        for &row in grid {
            let shifted = row >> k;
            for (dst, word) in table.iter_mut().zip(shifted.0) {
                dst.push(word);
            }
        }
    }
    table
}

#[inline(always)]
fn count_and4(a: &[u64], b: &[u64], c: &[u64], d: &[u64]) -> u64 {
    a.iter()
        .zip(b)
        .zip(c)
        .zip(d)
        .map(|(((a, b), c), d)| (a & b & c & d).count_ones() as u64)
        .sum()
}

fn part2(input: &str) -> u64 {
    let grid: Vec<Row<WIDTH>> = parse_grid_new(input);
    let (rows, cols) = get_r_c(input);
    let shifted = shift_table(&grid, rows - 1);

    // the corners will be at
    // corner            row     col
    // top                 r     rot
    // right         r + rot       n
    // left      r + n - rot       0
    // bottom          r + n   n-rot

    let mut result = 0;
    for n in 1..rows {
        let span = rows - n;

        // since right is shifted over by n, we can skip words w such that 64 * w + n >= cols, since they'll be all 0s
        let live_words = cols.saturating_sub(n).div_ceil(64);

        for rot in 0..n {
            for words in &shifted[..live_words] {
                let top = &words[rot * rows..][..span];
                let right = &words[n * rows + rot..];
                let left = &words[n - rot..];
                let bottom = &words[(n - rot) * rows + n..];
                result += count_and4(top, right, left, bottom);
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
