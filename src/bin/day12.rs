use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
type Room = [[u64; 4]; 4];
const INF: u64 = u64::MAX;
// A node is a doorway on a tile, numbered clockwise from north.
fn collapse(grid: &str, tiles: &HashMap<u8, Room>) -> Room {
    let n = grid.lines().next().unwrap().len();
    let mut graph = vec![Vec::new(); n * n * 4];
    let mut exits = Vec::new();
    let mut center = [0; 4];
    for (i, c) in grid.bytes().filter(|&c| c != b'\n').enumerate() {
        let x = i % n;
        let y = i / n;
        for (dir, row) in tiles[&c].iter().enumerate() {
            let node = i * 4 + dir;
            for (j, &cost) in row.iter().enumerate() {
                if j != dir && cost != INF {
                    graph[node].push((i * 4 + j, cost));
                }
            }
            if [y == 0, x == n - 1, y == n - 1, x == 0][dir] {
                exits.push(node);
                if (if dir % 2 == 0 { x } else { y }) == n / 2 {
                    center[dir] = node;
                }
            } else {
                let next = [i.wrapping_sub(n), i + 1, i + n, i.wrapping_sub(1)][dir];
                graph[node].push((next * 4 + (dir + 2) % 4, 1));
            }
        }
    }
    // Only the middle doorway on each side can reach another exit.
    // Check that invariant before discarding dead ends at each scale.
    let mut seen = vec![usize::MAX; graph.len()];
    for &start in &exits {
        if center.contains(&start) {
            continue;
        }
        let mut stack = vec![start];
        seen[start] = start;
        while let Some(i) = stack.pop() {
            for &(j, _) in &graph[i] {
                if seen[j] != start {
                    seen[j] = start;
                    stack.push(j);
                }
            }
        }
        assert!(exits.iter().all(|&e| e == start || seen[e] != start));
    }
    center.map(|start| {
        let mut dist = vec![INF; graph.len()];
        let mut queue = BinaryHeap::from([Reverse((0, start))]);
        dist[start] = 0;
        while let Some(Reverse((cost, i))) = queue.pop() {
            if cost != dist[i] {
                continue;
            }
            for &(j, d) in &graph[i] {
                if cost + d < dist[j] {
                    dist[j] = cost + d;
                    queue.push(Reverse((cost + d, j)));
                }
            }
        }
        center.map(|end| dist[end])
    })
}
fn solve(input: &str, expansions: usize) -> u64 {
    let cells = HashMap::from([(b'#', [[INF; 4]; 4]), (b'.', [[0; 4]; 4])]);
    let mut rooms = HashMap::new();
    let mut layouts = HashMap::new();
    for block in input.split("Room \"").skip(1) {
        let id = block.as_bytes()[0];
        let mut sections = block.trim().split("\n\n").skip(1);
        layouts.insert(id, sections.next().unwrap());
        rooms.insert(id, collapse(sections.next().unwrap(), &cells));
    }
    for _ in 0..=expansions {
        rooms = layouts
            .iter()
            .map(|(&id, grid)| (id, collapse(grid, &rooms)))
            .collect();
    }
    rooms[&b'T'][3][1]
}
// Part two is the final delivery action on the calendar.
fn main() {
    println!("Part 1: {}", solve(&aoc2026::input(12), 8));
}
