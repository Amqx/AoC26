aoc26::main!(9);

use self::Direction::*;

// # is obstruction - nothing can replace and nothing can pass through
// . is something we can choose to fill in
// trace types:
// - |: connects up and down, 2us to print
// - -: connects left and right, 3us to print
// - F: connects right and down, 5us to print
// - 7: connects left and down, 7us to print
// - L: connects right and up, 11us to print
// - J: connects left and up, 13us to print
// traces always connect to two other directions
// traces takes `base time * (1 + dist_to_top_of_board + 1000 * dist_to_left_of_board)` to print
// ex. 26 tiles tall and 3 tiles wide board, print in bottom right:
//     position factor of 2026 (1 + 25 + 2000)
//     if it were a J piece: `13 * 2026 = 26338` to print

type Grid = Vec<Vec<char>>;

const TRACES: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

fn to_cost(ch: char) -> Option<u64> {
    match ch {
        '|' => Some(2),
        '-' => Some(3),
        'F' => Some(5),
        '7' => Some(7),
        'L' => Some(11),
        'J' => Some(13),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [Up, Down, Left, Right];

    fn as_deltas(self) -> (isize, isize) {
        match self {
            Up => (-1, 0),
            Down => (1, 0),
            Left => (0, -1),
            Right => (0, 1),
        }
    }

    fn invert(self) -> Self {
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }
}

// Whether `ch` has an opening facing `dir`
fn connects(ch: char, dir: Direction) -> bool {
    match ch {
        '|' => matches!(dir, Up | Down),
        '-' => matches!(dir, Left | Right),
        'F' => matches!(dir, Right | Down),
        '7' => matches!(dir, Left | Down),
        'L' => matches!(dir, Up | Right),
        'J' => matches!(dir, Up | Left),
        _ => false,
    }
}

fn parse_grid(input: &str) -> Grid {
    input
        .trim_ascii()
        .lines()
        .map(|line| line.trim_ascii().chars().collect())
        .collect()
}

// Returns the coordinates of the cell in a direction of (r, c) if its within bounds
fn neighbour(grid: &Grid, r: usize, c: usize, dir: Direction) -> Option<(usize, usize)> {
    let (dr, dc) = dir.as_deltas();
    let r = r.checked_add_signed(dr).filter(|&r| r < grid.len())?;
    let c = c.checked_add_signed(dc).filter(|&c| c < grid[r].len())?;
    Some((r, c))
}

// Constraints that the neighbour in a direction places on us
// true if it opens towards us (so we need to satisfy it), false if it doesn't
// None if it's not solved yet (wall/ `.`)\
fn constraint(grid: &Grid, r: usize, c: usize, dir: Direction) -> Option<bool> {
    match neighbour(grid, r, c, dir) {
        None => Some(false),
        Some((nr, nc)) => match grid[nr][nc] {
            '.' => None,
            n => Some(connects(n, dir.invert())),
        },
    }
}

// Check if ch can be placed at (r, c) given its neighbours
fn fits(grid: &Grid, r: usize, c: usize, ch: char) -> bool {
    Direction::ALL
        .into_iter()
        .all(|d| constraint(grid, r, c, d).is_none_or(|need| connects(ch, d) == need))
}

fn calculate_cost(grid: &Grid) -> u64 {
    let mut total = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if let Some(base) = to_cost(ch) {
                total += base * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }
    total
}

// Deduce all mandatory pieces
fn deduce(input: &str) -> Grid {
    let mut grid = parse_grid(input);

    let mut changed = true;
    while changed {
        changed = false;
        for r in 0..grid.len() {
            for c in 0..grid[r].len() {
                if grid[r][c] != '.' {
                    continue;
                }
                let mut candidates = TRACES.into_iter().filter(|&ch| fits(&grid, r, c, ch));

                // If we have only one candidate it must go there
                if let (Some(ch), None) = (candidates.next(), candidates.next()) {
                    grid[r][c] = ch;
                    changed = true;
                }
            }
        }
    }

    grid
}

fn part1(input: &str) -> u64 {
    calculate_cost(&deduce(input))
}

// Checks if we're in a loop that doesn't go the full grid
fn closes_short_loop(grid: &Grid, r: usize, c: usize, total: usize) -> bool {
    let Some(mut dir) = Direction::ALL
        .into_iter()
        .find(|&d| connects(grid[r][c], d))
    else {
        return false;
    };

    let (mut cr, mut cc) = (r, c);
    let mut len = 1;

    loop {
        let Some(next) = neighbour(grid, cr, cc, dir) else {
            return false;
        };
        (cr, cc) = next;
        if (cr, cc) == (r, c) {
            return len < total;
        }
        let ch = grid[cr][cc];
        len += 1;

        let back = dir.invert();
        // '.' or '#' have no exits, meaning the path is still open
        let Some(d) = Direction::ALL
            .into_iter()
            .find(|&d| d != back && connects(ch, d))
        else {
            return false;
        };
        dir = d;
    }
}

// Try every piece until some set of pieces fills the grid as a full loop
fn solve(grid: &mut Grid, cells: &[(usize, usize)], total: usize) -> bool {
    let Some((&(r, c), rest)) = cells.split_first() else {
        return true;
    };

    for ch in TRACES {
        if !fits(grid, r, c, ch) {
            continue;
        }

        grid[r][c] = ch;
        if !closes_short_loop(grid, r, c, total) && solve(grid, rest, total) {
            return true;
        }
    }

    // undo and backtrack
    grid[r][c] = '.';
    false
}

fn part2(input: &str) -> u64 {
    // continue from part 1
    let mut grid = deduce(input);

    let mut cells = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == '.' {
                cells.push((r, c));
            }
        }
    }
    let total = grid.iter().flatten().filter(|&&ch| ch != '#').count();

    assert!(solve(&mut grid, &cells, total), "no single loop exists");
    calculate_cost(&grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_SMALL: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

    const EXAMPLE_LARGE: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_part1p1() {
        // Deduced board:
        // F-7#F7
        // L.....
        // F..JF.
        // L..7..
        // F.....
        // L-J#LJ
        assert_eq!(part1(EXAMPLE_SMALL), 290521);
    }

    #[test]
    fn test_part1p2() {
        // Already filled board
        const TEST: &str = "F-7
|#|
L-J";

        assert_eq!(part1(TEST), 50104);
    }

    #[test]
    fn test_part1p3() {
        // Deduced board:
        // F7F-.....7
        // |||F..|L..
        // ..||FJL-..
        // ...LJF-..J
        // L..7#L..-7
        // F..JF-.F7|
        // |F7#L..|||
        // |||F...JLJ
        // ||||..---7
        // LJLJL----J
        assert_eq!(part1(EXAMPLE_LARGE), 1853455);
    }

    #[test]
    fn test_part2p1() {
        // Closed loop board
        // F-7#F7
        // L7|FJ|
        // FJLJFJ
        // L7F7L7
        // FJ|L7|
        // L-J#LJ
        assert_eq!(part2(EXAMPLE_SMALL), 662985);
    }

    #[test]
    fn test_part2p2() {
        // Closed loop board
        // F7F-7F7F-7
        // |||FJ||L7|
        // ||||FJL-J|
        // |LJLJF---J
        // L--7#L---7
        // F--JF-7F7|
        // |F7#L7||||
        // |||F7|LJLJ
        // |||||L---7
        // LJLJL----J
        assert_eq!(part2(EXAMPLE_LARGE), 2663193);
    }
}
