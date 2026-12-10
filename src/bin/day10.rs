aoc26::main!(10);

use self::Cell::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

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

// part 2: no longer controlling individual robot
// each instruction now moves all robots at the same time
// if a robot cannot perform an instruction it no-ops
// robots can leave shelters when they receive a valid instruction
// NO ROBOT CAN OCCUPY THE SAME SQUARE AT THE SAME TIME!

fn step(reg: &Region, robots: &[Coord], (dr, dc): (isize, isize)) -> Vec<Coord> {
    // sort the robots along the direction of travel
    // that way a robot that vacated a spot allows another to move into its old spot
    let mut order: Vec<usize> = (0..robots.len()).collect();
    order.sort_by_key(|&i| {
        let (r, c) = robots[i];
        -(r as isize * dr + c as isize * dc)
    });

    let mut pos = robots.to_vec();
    let mut occupied: HashSet<Coord> = robots.iter().copied().collect();

    for i in order {
        let (r, c) = pos[i];
        let (new_r, new_c) = (r as isize + dr, c as isize + dc);
        if new_r < 0 || new_c < 0 || new_r as usize >= reg.len() || new_c as usize >= reg[0].len() {
            continue;
        }
        let next = (new_r as usize, new_c as usize);

        // if the next step is a wall or occupied its a no-op
        if region_get(reg, next) == Crystal || occupied.contains(&next) {
            continue;
        }
        occupied.remove(&(r, c));
        occupied.insert(next);
        pos[i] = next;
    }

    pos
}

// distance from any grid cell to its closest shelter
fn shelter_dist(reg: &Region, shelters: &[Coord]) -> Vec<Vec<u64>> {
    let mut dist = vec![vec![u64::MAX; reg[0].len()]; reg.len()];
    let mut queue = VecDeque::new();

    for &s in shelters {
        dist[s.0][s.1] = 0;
        queue.push_back(s);
    }

    while let Some(pt) = queue.pop_front() {
        for n in get_valid_surrounding_cells(reg, pt) {
            // only fill if its not wall and not already filled in
            if region_get(reg, n) != Crystal && dist[n.0][n.1] == u64::MAX {
                dist[n.0][n.1] = dist[pt.0][pt.1] + 1; // +1 cost
                queue.push_back(n);
            }
        }
    }
    dist
}

// A* heuristic using the shelter distances
// state is positions of all robots currently
fn heuristic(dist: &[Vec<u64>], state: &[Coord]) -> u64 {
    state.iter().map(|&(r, c)| dist[r][c]).max().unwrap()
}

fn astar(reg: &Region, mut robots: Vec<Coord>, shelters: &[Coord]) -> u64 {
    let dist = shelter_dist(reg, shelters);
    robots.sort();

    // best known number of moves to reach each state
    let mut best: HashMap<Vec<Coord>, u64> = HashMap::new();

    // min-heap ordered by (cost so far + heuristic)
    // use REVERSE to sort as a minheap
    let mut heap = BinaryHeap::new();

    best.insert(robots.clone(), 0);
    heap.push(Reverse((heuristic(&dist, &robots), 0u64, robots)));

    while let Some(Reverse((_, cost, state))) = heap.pop() {
        // we already got a cheaper path here
        if best[&state] < cost {
            continue;
        }

        // the heuristic doesn't overestimate
        // first goal popped is optimal
        if state.iter().all(|&p| region_get(reg, p) == Shelter) {
            return cost;
        }

        for dir in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let mut next = step(reg, &state, dir);
            next.sort();
            let next_cost = cost + 1;

            // only follow this branch if its actually better
            if best.get(&next).is_none_or(|&old| next_cost < old) {
                best.insert(next.clone(), next_cost);
                heap.push(Reverse((
                    next_cost + heuristic(&dist, &next),
                    next_cost,
                    next,
                )));
            }
        }
    }

    panic!("no solutions found???")
}

fn part2(input: &str) -> u64 {
    input
        .trim_ascii()
        .split("\n\n")
        .map(parse_region)
        .map(|(reg, robots, shelters)| astar(&reg, robots, &shelters))
        .product()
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
        assert_eq!(part1(EXAMPLE), 28 * 36 * 48);
    }

    #[test]
    fn test_part2() {
        // 21, 16, 34
        assert_eq!(part2(EXAMPLE), 21 * 16 * 34);
    }
}
