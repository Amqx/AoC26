use crate::Cell::*;

aoc26::main!(3);

// Initial ideas for part 1:
// build a big grid, work outwards
// time complexity: for n x n grid:
// at layer n: walk over n, then walk down n: n^2
// for 1:n -> n^3
// how to reduce complexity?

// O(n^3) DEMON COMING OUT RAAAAA

#[derive(Debug, PartialEq, Eq, Hash)]
enum Cell {
    Tree,
    Field,
}

fn part1(input: &str) -> u64 {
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

    let rows = grid.len();
    let cols = grid[0].len();

    let mut result: u64 = 0;

    // for each possible square size of side length n
    for n in 2..=rows.min(cols) {
        // find all the possible squares of this size
        // we iterate 0 to cols - n + 1
        // ex. size 3, cols = 15
        // 0 to 15 -3 + 1 -> 13
        // 0..13
        // 0..=12
        // 12, 13, 14, indexing into last doesn't panic
        for r in 0..(rows - (n - 1)) {
            for c in 0..(cols - (n - 1)) {
                // top left: [r, c]
                // top right: [r, c + (n-1)]
                // bottom left: [r + (n-1), c]
                // bottom right: [r + (n-1), c + (n-1)]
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
    let _ = input;
    0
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
    #[ignore]
    fn test_part2p1() {
        const TEST: &str = "";
        assert_eq!(part2(TEST), 0);
    }
}
