use crate::Cell::*;

aoc26::main!(3);

#[derive(Debug, PartialEq, Eq, Hash)]
enum Cell {
    Tree,
    Field,
}

fn parse_grid(input: &str) -> Vec<Vec<Cell>> {
    let mut grid: Vec<Vec<Cell>> = Vec::new();

    for row in input.trim_ascii().lines() {
        let mut curr: Vec<Cell> = Vec::new();
        for c in row.bytes() {
            if c == b'#' {
                curr.push(Tree)
            } else {
                curr.push(Field)
            }
        }
        grid.push(curr)
    }

    grid
}

fn part1(input: &str) -> u64 {
    let grid = parse_grid(input);

    let rows = grid.len();
    let cols = grid[0].len();

    let mut result: u64 = 0;

    for n in 2..=rows.min(cols) {
        for r in 0..(rows - (n - 1)) {
            for c in 0..(cols - (n - 1)) {
                result += (grid[r][c] == Tree
                    && grid[r][c + (n - 1)] == Tree
                    && grid[r + (n - 1)][c] == Tree
                    && grid[r + (n - 1)][c + (n - 1)] == Tree) as u64
            }
        }
    }

    result
}

fn part2(input: &str) -> u64 {
    let grid = parse_grid(input);

    let rows = grid.len();
    let cols = grid[0].len();

    let mut result: u64 = 0;

    let k = rows.min(cols);
    for n in 2..=k {
        for rot in 0..n - 1 {
            for r in 0..(rows - (n - 1)) {
                for c in 0..(cols - (n - 1)) {
                    let corners: [(usize, usize); 4] = [
                        (r, c + rot),                     // top left
                        (r + rot, c + (n - 1)),           // top right
                        (r + (n - 1) - rot, c),           // bot left
                        (r + (n - 1), c + (n - 1) - rot), // bot right
                    ];
                    let mut add = true;
                    for corner in corners {
                        add &= grid[corner.0][corner.1] == Tree;
                    }
                    result += add as u64;
                }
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
