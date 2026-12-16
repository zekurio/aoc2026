use std::collections::BTreeMap;
fn main() {
    let input = aoc2026::input(11);
    let mut acc = 2026i128;
    // No preimage can be farther from zero than 2026 plus all absolute shifts.
    let limit = 2026
        + input
            .split_whitespace()
            .filter_map(|s| s.parse::<i128>().ok())
            .map(i128::abs)
            .sum::<i128>();
    // A difference map stores how many starting IDs reach each accumulator value.
    let mut changes = BTreeMap::from([(-limit, 1i128), (limit + 1, -1)]);
    for line in input.lines() {
        let t: Vec<_> = line.split_whitespace().collect();
        let add = t[3] == "+";
        let x: i128 = t[if add { 4 } else { 2 }].parse().unwrap();
        let op = |v| if add { v + x } else { x - v };
        let (cut, lower) = if t.len() == 5 {
            (0, false)
        } else {
            let y: i128 = t[8].parse().unwrap();
            if t[7] == "<" {
                (y, true)
            } else {
                (y + 1, false)
            }
        };
        let active = |v| t.len() == 5 || (v < cut) == lower;
        if active(acc) {
            acc = op(acc);
        }
        changes.entry(cut).or_default();
        let mut next = BTreeMap::new();
        let mut count = 0;
        let mut prev = 0;
        for (v, delta) in changes {
            if count != 0 {
                let (a, b) = if active(prev) {
                    (op(prev), op(v - 1))
                } else {
                    (prev, v - 1)
                };
                *next.entry(a.min(b)).or_default() += count;
                *next.entry(a.max(b) + 1).or_default() -= count;
            }
            prev = v;
            count += delta;
        }
        next.retain(|_, n| *n != 0);
        changes = next;
    }
    let p = changes.range(..=2026).map(|(_, n)| n).sum::<i128>();
    println!("Part 1: {acc}, Part 2: {p}");
}
