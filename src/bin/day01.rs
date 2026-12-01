// 2026 AoC Day 1
// https://adventofcode.com/2026/day/1

use std::collections::HashMap;

struct Counter {
    value: u64,
    count: usize,
}

fn main() {
    let input = aoc2026::input(1);

    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        let Ok(value) = line.trim().parse::<u64>() else {
            continue;
        };
        *counts.entry(value).or_insert(0) += 1;
    }

    let mut counters: Vec<Counter> = counts
        .into_iter()
        .map(|(value, count)| Counter { value, count })
        .collect();
    counters.sort_unstable_by(|a, b| b.count.cmp(&a.count).then(a.value.cmp(&b.value)));

    let part1: u64 = counters.iter().take(3).map(|c| c.value).product();
    let part2: u64 = counters.iter().rev().take(3).map(|c| c.value).product();

    println!("Part 1: {part1}, Part 2: {part2}");
}
