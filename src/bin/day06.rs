use aoc26::helpers::complex::ComplexNum;
use std::collections::{HashMap, HashSet};

aoc26::main!(6);

type Graph = HashMap<u32, HashSet<u32>>;

fn parse(input: &str) -> Graph {
    let mut graph = Graph::new();
    for line in input.trim_ascii().lines() {
        let (id, rest) = line.split_once('-').unwrap();
        let id: u32 = id.trim().parse().unwrap();
        for other in rest.split(',').map(|s| s.trim().parse::<u32>().unwrap()) {
            graph.entry(other).or_default().insert(id);
            graph.entry(id).or_default().insert(other);
        }
    }
    graph
}

fn part1(input: &str) -> u64 {
    let graph = parse(input);
    let mut alive: HashSet<u32> = graph.keys().copied().collect();

    // the outer ring is every node with fewer than 4 neighbours
    let mut frontier: HashSet<u32> = graph
        .iter()
        .filter(|(_, n)| n.len() < 4)
        .map(|(&id, _)| id)
        .collect();

    // peel rings until only the center is left
    loop {
        if frontier.len() == alive.len() {
            return *frontier.iter().next().unwrap() as u64;
        }

        for id in &frontier {
            alive.remove(id);
        }

        frontier = frontier
            .iter()
            .flat_map(|id| &graph[id])
            .filter(|n| alive.contains(n))
            .copied()
            .collect();
    }
}

fn build_table(graph: &Graph) -> HashMap<u32, (i64, i64)> {
    let n = (graph.len() as f64).sqrt().round() as usize;
    let corner = *graph.iter().find(|(_, v)| v.len() == 2).unwrap().0;

    let mut placed = HashSet::from([corner]);
    let mut grid = vec![vec![0u32; n]; n];
    grid[0][0] = corner;

    // top row: follow the edge from the inital corner
    for c in 1..n {
        let next = *graph[&grid[0][c - 1]]
            .iter()
            .find(|x| !placed.contains(x) && graph[x].len() < 4)
            .unwrap();
        grid[0][c] = next;
        placed.insert(next);
    }

    // every later cell is the one unplaced neighbour of the cell above it
    for r in 1..n {
        for c in 0..n {
            let below = *graph[&grid[r - 1][c]]
                .iter()
                .find(|x| !placed.contains(x))
                .unwrap();
            grid[r][c] = below;
            placed.insert(below);
        }
    }

    grid.iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .map(move |(c, &id)| (id, (c as i64, r as i64)))
        })
        .collect()
}

fn part2(input: &str) -> String {
    solve_part2(input, [(47, 30), (29, 59), (56, 35)], 2026)
}

fn solve_part2(input: &str, known: [(i32, i32); 3], target_id: u32) -> String {
    let positions = build_table(&parse(input));
    let local = |id: u32| {
        let (x, y) = positions[&id];
        ComplexNum(x as f64, y as f64)
    };
    let [p1, p2, p3] = known.map(ComplexNum::from);

    for mirrored in [false, true] {
        let orient = |z: ComplexNum| if mirrored { ComplexNum(z.0, -z.1) } else { z };
        let (z1, z2) = (orient(local(1)), orient(local(2)));

        let c = (p2 - p1) / (z2 - z1);
        let d = p1 - c * z1;
        let to_world = |z: ComplexNum| c * orient(z) + d;

        let mapped = to_world(local(3));
        if (mapped.0 - p3.0).abs() < 1e-6 && (mapped.1 - p3.1).abs() < 1e-6 {
            let pos = to_world(local(target_id));
            return format!("{},{}", pos.0.round() as i64, pos.1.round() as i64);
        }
    }

    unreachable!("no orientation fits the given positions")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            solve_part2(EXAMPLE, [(11, 20), (10, 22), (12, 20)], 7),
            "12,22"
        );
    }
}
