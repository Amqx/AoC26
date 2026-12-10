aoc26::main!(10);

use self::Cell::*;
use std::collections::HashSet;

// # are crystals
// . are paths
// S is a shelter
// @ is a robot
// robots can move up, down, left, and right
// robots can NOT move into crystal squares
// robots cannot simultaneously take the same square

// part 1: min cost to navigate all robots onto a shelter square for all regions
// return: all costs multiplied together
// simple bfs to all reachable shelters for all robots
// find the lowest cost combination for the robots

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Cell {
    Path,
    Crystal,
    Shelter,
    Robot,
}

impl Cell {
    fn from_u8(c: &u8) -> Self {
        match c {
            b'.' => Path,
            b'#' => Crystal,
            b'@' => Robot,
            b'S' => Shelter,
            _ => panic!("Invalid input found!!!!"),
        }
    }
}

type Region = Vec<Vec<Cell>>;

fn region_get(reg: &Region, c: Coord) -> Cell {
    reg[c.0][c.1]
}

type Coord = (usize, usize);

fn get_valid_surrounding_cells(reg: &Region, center: Coord) -> Vec<Coord> {
    // directions are up, down, left, and right
    let mut v = Vec::new();

    let (r, c) = center;
    if r > 0 {
        v.push((r - 1, c));
    }
    if c > 0 {
        v.push((r, c - 1));
    }
    if r < reg.len() - 1 {
        v.push((r + 1, c));
    }
    if c < reg[0].len() - 1 {
        v.push((r, c + 1));
    }
    v
}

/// returns (Region, Robot coordinates, Shelter coordinates)
fn parse_region(input: &str) -> (Region, Vec<Coord>, Vec<Coord>) {
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    let mut reg = Vec::new();

    for (r, line) in input.lines().enumerate() {
        let mut v = Vec::new();
        for (c, ch) in line.as_bytes().iter().enumerate() {
            let cell = Cell::from_u8(ch);
            if cell == Robot {
                robots.push((r, c));
            } else if cell == Shelter {
                shelters.push((r, c));
            }
            v.push(cell);
        }
        reg.push(v)
    }

    (reg, robots, shelters)
}

// bfs to all reachable shelters
fn bfs(reg: &Region, robot: Coord, shelters: &[Coord]) -> Vec<(Coord, usize)> {
    let mut visited: HashSet<Coord> = HashSet::new();
    let mut found: Vec<(Coord, usize)> = Vec::new(); // shelter, cost
    let mut frontier: Vec<Coord> = get_valid_surrounding_cells(reg, robot);
    let mut cost: usize = 1;

    while !frontier.is_empty() {
        let mut new_frontier: Vec<Coord> = Vec::new();
        for pt in frontier {
            // check if we've been here
            if visited.contains(&pt) || region_get(reg, pt) == Crystal {
                continue;
            }
            visited.insert(pt);

            // if its a shelter we've found add it to the list
            if region_get(reg, pt) == Shelter {
                found.push((pt, cost));
            }

            // add the new points
            new_frontier.extend(get_valid_surrounding_cells(reg, pt))
        }

        if found.len() == shelters.len() {
            break;
        }
        frontier = new_frontier;
        cost += 1;
    }

    found
}

fn assign(
    reachability: &[Vec<(Coord, usize)>],
    i: usize,
    used: &mut Vec<Coord>,
    cost_so_far: usize,
    mut best: usize,
) -> usize {
    if i == reachability.len() {
        return cost_so_far.min(best);
    }

    for &(shelter, cost) in &reachability[i] {
        if used.contains(&shelter) {
            continue;
        }

        let total = cost_so_far + cost;
        if total >= best {
            continue;
        }

        used.push(shelter);
        best = assign(reachability, i + 1, used, total, best);
        used.pop();
    }

    best
}

fn solve_region(r: Region, robots: Vec<Coord>, shelters: Vec<Coord>) -> u64 {
    // vector where each item is a robot's reachable shelters
    // (shelter coordinate, min cost to reach)
    let reachability: Vec<Vec<(Coord, usize)>> = robots
        .iter()
        .map(|&robot| bfs(&r, robot, &shelters))
        .collect();

    let mut used: Vec<Coord> = Vec::new();
    assign(&reachability, 0, &mut used, 0, usize::MAX) as u64
}

fn part1(input: &str) -> u64 {
    let regions: Vec<_> = input.trim_ascii().split("\n\n").map(parse_region).collect();
    regions
        .into_iter()
        .map(|(r, rb, s)| solve_region(r, rb, s))
        .product()
}

fn part2(input: &str) -> u64 {
    let region: Vec<_> = input.trim_ascii().split("\n\n").map(parse_region).collect();
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn test_part1() {
        // 28, 36, 48
        assert_eq!(part1(EXAMPLE), 48384);
    }

    #[test]
    #[ignore]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
