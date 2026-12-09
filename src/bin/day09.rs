aoc26::main!(9);

use self::Direction::*;

use self::State::*;

// # is obstruction - nothing can replace and nothing can pass through
// . is something we can choose to fill in through deduction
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

// part 1:
// sum up print time of all present undamaged piece + deducible pieces
// recursion?
// at each step of the dot, if its already filled or we cannot deduce the type then return None
// if we can deduce the type, fill it in, then recurse the sums of all connecting nodes, then return Some<sum>
// start this recursion on every cell until we reach the finish line

fn parse_grid(input: &str) -> Vec<Vec<char>> {
    let mut res: Vec<Vec<char>> = Vec::new();
    for line in input.trim_ascii().lines() {
        res.push(line.trim_ascii().bytes().map(|b| b as char).collect())
    }

    res
}

#[derive(Debug, PartialEq, Eq)]
enum State {
    DontGoThatWay,
    MustGoThatWay,
    NoRestrictions,
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn as_horiz_val(&self) -> i64 {
        match self {
            Left => -1,
            Right => 1,
            Up => 0,
            Down => 0,
        }
    }

    fn as_vert_val(&self) -> i64 {
        match self {
            Left => 0,
            Right => 0,
            Up => -1,
            Down => 1,
        }
    }

    fn invert(&self) -> Self {
        match self {
            Left => Right,
            Right => Left,
            Up => Down,
            Down => Up,
        }
    }
}

// let dir be the direction we're coming from
// ex using c as our position
//   a
// b c d
//   e
// going to a uses direction Up
// going to e uses direction Down
// going to b uses direction Left
// going to d uses direction Right
fn parse_state(grid: &[Vec<char>], row: i64, col: i64, dir: Direction) -> State {
    if row < 0
        || col < 0
        || row >= grid.len() as i64
        || col >= grid[0].len() as i64
        || grid[row as usize][col as usize] == '#'
    {
        return DontGoThatWay;
    }

    match grid[row as usize][col as usize] {
        '|' => {
            if dir == Up || dir == Down {
                return MustGoThatWay;
            }
        }
        '-' => {
            if dir == Left || dir == Right {
                return MustGoThatWay;
            }
        }
        'J' => {
            if dir == Down || dir == Right {
                return MustGoThatWay;
            }
        }
        'L' => {
            if dir == Down || dir == Left {
                return MustGoThatWay;
            }
        }
        '7' => {
            if dir == Up || dir == Right {
                return MustGoThatWay;
            }
        }
        'F' => {
            if dir == Up || dir == Left {
                return MustGoThatWay;
            }
        }
        '.' => return NoRestrictions,
        _ => {}
    }

    // if nothing matched that means there's something there that isn't a . that we can't point into
    DontGoThatWay
}

fn create_candidates(l: State, r: State, a: State, d: State) -> Vec<char> {
    const SHAPES: [(char, bool, bool, bool, bool); 6] = [
        ('|', true, true, false, false),
        ('-', false, false, true, true),
        ('F', false, true, false, true),
        ('7', false, true, true, false),
        ('L', true, false, false, true),
        ('J', true, false, true, false),
    ];

    fn fits(state: &State, connects: bool) -> bool {
        match state {
            MustGoThatWay => connects,
            DontGoThatWay => !connects,
            NoRestrictions => true,
        }
    }

    SHAPES
        .iter()
        .filter(|&&(_, up, down, left, right)| {
            fits(&a, up) && fits(&d, down) && fits(&l, left) && fits(&r, right)
        })
        .map(|&(ch, ..)| ch)
        .collect()
}

fn calculate_cost(grid: &[Vec<char>]) -> u64 {
    let mut total = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            let base = match ch {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => continue, // '#' and undeduced '.'
            };
            total += base * (1 + r as u64 + 1000 * c as u64);
        }
    }
    total
}

fn deduce(input: &str) -> Vec<Vec<char>> {
    let mut grid = parse_grid(input);

    let rows = grid.len() as i64;
    let cols = grid[0].len() as i64;

    loop {
        let mut changed = false;

        for r in 0..rows {
            for c in 0..cols {
                if grid[r as usize][c as usize] != '.' {
                    continue;
                }
                let left = parse_state(&grid, r, c - 1, Left);
                let right = parse_state(&grid, r, c + 1, Right);
                let up = parse_state(&grid, r - 1, c, Up);
                let down = parse_state(&grid, r + 1, c, Down);

                let candidates: Vec<char> = create_candidates(left, right, up, down);
                if candidates.len() != 1 {
                    continue;
                }

                changed = true;
                grid[r as usize][c as usize] = candidates[0];
            }
        }
        if !changed {
            break;
        }
    }

    grid
}

fn part1(input: &str) -> u64 {
    let grid = deduce(input);

    calculate_cost(&grid)
}

fn should_we_go_that_way(ch: char, dir: Direction) -> bool {
    match ch {
        '#' | '.' => false,
        '|' => dir == Up || dir == Down,
        '-' => dir == Left || dir == Right,
        'F' => dir == Right || dir == Down,
        '7' => dir == Left || dir == Down,
        'L' => dir == Up || dir == Right,
        'J' => dir == Up || dir == Left,
        _ => unreachable!(),
    }
}

fn get(g: &[Vec<char>], r: i64, c: i64) -> Option<char> {
    if r < 0 || c < 0 || r >= g.len() as i64 || c >= g[0].len() as i64 {
        return None;
    }
    Some(g[r as usize][c as usize])
}

fn compatible(grid: &[Vec<char>], ch: char, r: i64, c: i64, dir: Direction) -> bool {
    let n = get(grid, r + dir.as_vert_val(), c + dir.as_horiz_val());

    if should_we_go_that_way(ch, dir) {
        if n.is_none() {
            return false;
        }
        let n = n.expect("Already checked");

        n != '#' && (n == '.' || should_we_go_that_way(n, dir.invert()))
    } else {
        if n.is_none() {
            return true;
        }
        let n = n.expect("Already checked");

        n == '#' || n == '.' || !should_we_go_that_way(n, dir.invert())
    }
}

fn dont_close_small_loops(grid: &[Vec<char>], r: i64, c: i64, total: usize) -> bool {
    let ch = grid[r as usize][c as usize];
    const DIRS: [Direction; 4] = [Up, Down, Left, Right];
    let Some(mut dir) = DIRS.into_iter().find(|&d| should_we_go_that_way(ch, d)) else {
        return false;
    };

    // follow the loop around, if we make it back to ourselves that means we closed a small loop
    // which is bad :(
    let (mut cr, mut cc) = (r, c);
    let mut len = 1;

    loop {
        cr += dir.as_vert_val();
        cc += dir.as_horiz_val();
        if (cr, cc) == (r, c) {
            return len < total;
        }
        let Some(n) = get(grid, cr, cc) else {
            return false;
        };
        if n == '.' || n == '#' {
            return false; // path is still open
        }
        len += 1;
        let back = dir.invert();
        let Some(next) = DIRS
            .into_iter()
            .find(|&d| d != back && should_we_go_that_way(n, d))
        else {
            return false;
        };
        dir = next;
    }
}

fn solve(grid: &mut [Vec<char>], cells: &Vec<(i64, i64)>, i: usize, total: usize) -> bool {
    // solve done
    if cells.len() == i {
        return true;
    }

    let (r, c) = cells[i];

    let needs_up = should_we_go_that_way(get(grid, r - 1, c).unwrap_or('#'), Down);
    let needs_left = should_we_go_that_way(get(grid, r, c - 1).unwrap_or('#'), Right);

    for ch in ['|', '-', 'F', '7', 'L', 'J'] {
        if should_we_go_that_way(ch, Up) != needs_up
            || should_we_go_that_way(ch, Left) != needs_left
        {
            continue;
        }

        if !compatible(grid, ch, r, c, Right) {
            continue;
        }
        if !compatible(grid, ch, r, c, Down) {
            continue;
        }

        grid[r as usize][c as usize] = ch;

        if dont_close_small_loops(grid, r, c, total) {
            continue;
        }

        if solve(grid, cells, i + 1, total) {
            return true;
        }
    }

    // undo and backtrack
    grid[r as usize][c as usize] = '.';

    false
}

fn part2(input: &str) -> u64 {
    // continue from where part 1 left us
    let mut grid = deduce(input);
    let mut cells: Vec<(i64, i64)> = Vec::new();
    for r in 0..grid.len() {
        for c in 0..grid[0].len() {
            if grid[r][c] == '.' {
                cells.push((r as i64, c as i64));
            }
        }
    }
    let total = grid.iter().flatten().filter(|&&ch| ch != '#').count();
    assert!(solve(&mut grid, &cells, 0, total));

    calculate_cost(&grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1p1() {
        const TEST: &str = "...#..
......
F...F.
L..7..
......
...#..
";

        // Deduced board:
        // F-7#F7
        // L.....
        // F..JF.
        // L..7..
        // F.....
        // L-J#LJ
        assert_eq!(part1(TEST), 290521);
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
        const TEST: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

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

        assert_eq!(part1(TEST), 1853455);
    }

    #[test]
    fn test_part2p1() {
        const TEST: &str = "...#..
......
F...F.
L..7..
......
...#..
";

        // Closed loop board
        // F-7#F7
        // L7|FJ|
        // FJLJFJ
        // L7F7L7
        // FJ|L7|
        // L-J#LJ

        assert_eq!(part2(TEST), 662985);
    }

    #[test]
    fn test_part2p2() {
        const TEST: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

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

        assert_eq!(part2(TEST), 2663193);
    }
}
