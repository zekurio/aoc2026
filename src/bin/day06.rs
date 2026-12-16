use std::collections::{HashMap, HashSet, VecDeque};

fn main() {
    let input = aoc2026::input(6);
    let mut graph = HashMap::<usize, HashSet<usize>>::new();
    for line in input.lines() {
        let mut ids = line.split(['-', ',']).map(|s| s.parse().unwrap());
        let a = ids.next().unwrap();
        for b in ids {
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
    }
    let side = graph.len().isqrt() as i32;
    let corners: Vec<_> = graph
        .keys()
        .copied()
        .filter(|i| graph[i].len() == 2)
        .collect();
    let distances = |start| {
        let mut dist = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);
        while let Some(i) = queue.pop_front() {
            for &j in &graph[&i] {
                if !dist.contains_key(&j) {
                    dist.insert(j, dist[&i] + 1);
                    queue.push_back(j);
                }
            }
        }
        dist
    };
    // Try each ordered pair of adjacent corners as the origin and positive x corner.
    for &a in &corners {
        let left = distances(a);
        for &b in &corners {
            if left[&b] != side - 1 {
                continue;
            }
            let right = distances(b);
            let pos = |i| {
                let x = (left[&i] - right[&i] + side - 1) / 2;
                (x, left[&i] - x)
            };
            let (u, v) = pos(1);
            let aligned = |i| {
                let (x, y) = pos(i);
                (x - u + 47, y - v + 30)
            };
            if aligned(2) == (29, 59) && aligned(3) == (56, 35) {
                let center = graph
                    .keys()
                    .find(|&&i| pos(i) == (side / 2, side / 2))
                    .unwrap();
                let (x, y) = aligned(2026);
                println!("Part 1: {center}, Part 2: {x},{y}");
                return;
            }
        }
    }
    panic!("No matching orientation")
}
