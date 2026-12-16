use std::collections::{BTreeMap, HashMap};
fn pair(s: &str) -> [f64; 2] {
    let (x, y) = s.split_once(',').unwrap();
    [x.parse().unwrap(), y.parse().unwrap()]
}
fn main() {
    let input = aoc2026::input(7);
    // Sparse elimination, solving both coordinates with the same row operations.
    let mut basis = HashMap::<&str, (BTreeMap<&str, f64>, [f64; 2])>::new();
    for line in input.lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        let mut row = BTreeMap::from([(fields[0], 1.)]);
        let mut rhs = match fields[2] {
            "at" => pair(fields[3]),
            "between" => {
                for i in [3, 5] {
                    *row.entry(fields[i]).or_default() -= 0.5;
                }
                [0., 0.]
            }
            offset => {
                *row.entry(fields[4]).or_default() -= 1.;
                pair(offset)
            }
        };
        while let Some((key, c)) = row.pop_first() {
            if c == 0. {
                continue;
            }
            if let Some((other, b)) = basis.get(key) {
                for (&k, v) in other {
                    *row.entry(k).or_default() -= c * v;
                }
                for i in 0..2 {
                    rhs[i] -= c * b[i];
                }
            } else {
                for v in row.values_mut() {
                    *v /= c;
                }
                basis.insert(key, (row, rhs.map(|v| v / c)));
                break;
            }
        }
    }
    let mut keys: Vec<_> = basis.keys().copied().collect();
    keys.sort_unstable();
    let mut points = HashMap::<&str, [f64; 2]>::new();
    for k in keys.into_iter().rev() {
        let (row, mut p) = basis.remove(k).unwrap();
        for (name, c) in row {
            if c != 0. {
                let q = points.get(name).copied().unwrap_or_default();
                for i in 0..2 {
                    p[i] -= c * q[i];
                }
            }
        }
        points.insert(k, p);
    }
    let show = |k: &str| {
        let [x, y] = points[k];
        format!("{x:.0},{y:.0}")
    };
    println!("Part 1: {}, Part 2: {}", show("SHOVEL"), show("X"));
}
