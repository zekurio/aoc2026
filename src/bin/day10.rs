use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
fn solve(region: &str) -> (usize, usize) {
    let map = region.as_bytes();
    let w = region.lines().next().unwrap().len() + 1;
    let positions = |c| {
        map.iter()
            .enumerate()
            .filter_map(move |(i, &t)| (t == c).then_some(i))
            .collect::<Vec<_>>()
    };
    let robots = positions(b'@');
    let goals = positions(b'S');
    let moves = |i: usize| [i - w, i + 1, i + w, i - 1].map(|j| if map[j] == b'#' { i } else { j });
    // Each robot is in a separate maze with one shelter.
    let mut dist = vec![usize::MAX; map.len()];
    let mut queue = VecDeque::new();
    for goal in goals {
        dist[goal] = 0;
        queue.push_back(goal);
    }
    while let Some(i) = queue.pop_front() {
        for j in moves(i) {
            if dist[j] == usize::MAX {
                dist[j] = dist[i] + 1;
                queue.push_back(j);
            }
        }
    }
    let single = robots.iter().map(|&i| dist[i]).sum();
    // A broadcast can reduce the largest remaining distance by at most one.
    let bound = |state: &[usize]| state.iter().map(|&i| dist[i]).max().unwrap();
    let mut open = BinaryHeap::from([(Reverse(bound(&robots)), 0, robots.clone())]);
    let mut best = HashMap::from([(robots, 0)]);
    while let Some((Reverse(f), steps, state)) = open.pop() {
        if f == steps {
            return (single, steps);
        }
        if best[&state] < steps {
            continue;
        }
        for d in 0..4 {
            let next: Vec<_> = state.iter().map(|&i| moves(i)[d]).collect();
            let cost = best.entry(next.clone()).or_insert(usize::MAX);
            if steps + 1 < *cost {
                *cost = steps + 1;
                open.push((Reverse(*cost + bound(&next)), *cost, next));
            }
        }
    }
    unreachable!()
}
fn main() {
    let input = aoc2026::input(10);
    let mut p = 1;
    let mut q = 1;
    for region in input.trim().split("\n\n") {
        let (a, b) = solve(region);

        p *= a;
        q *= b;
    }
    println!("Part 1: {p}, Part 2: {q}");
}
