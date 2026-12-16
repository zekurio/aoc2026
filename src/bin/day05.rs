// 2026 AoC Day 5
// https://adventofcode.com/2026/day/5
use std::collections::HashSet;

enum Button {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse(tok: &str) -> Button {
        match tok {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            _ if tok.starts_with('*') => Button::Mul(tok[1..].parse().unwrap()),
            _ if tok.starts_with('/') => Button::Div(tok[1..].parse().unwrap()),
            _ => match tok.split_once("->") {
                Some((a, b)) => Button::Replace(a.into(), b.into()),
                None => Button::Append(tok.into()),
            },
        }
    }

    fn press(&self, v: u128) -> u128 {
        match self {
            Button::Append(a) if v == 0 => a.parse().unwrap(),
            Button::Append(a) => format!("{v}{a}").parse().unwrap(),
            Button::Mul(a) => v * a,
            Button::Div(a) => v / a,
            Button::Replace(a, b) => v.to_string().replace(a.as_str(), b).parse().unwrap(),
            Button::Oct => format!("{v:o}").parse().unwrap(),
            Button::Bksp => v / 10,
        }
    }
}

fn solve(input: &str, presses: usize) -> u128 {
    let buttons: Vec<Button> = input
        .split('[')
        .skip(1)
        .filter_map(|s| s.split_once(']').map(|(t, _)| Button::parse(t)))
        .collect();

    let mut seen = HashSet::from([0u128]);
    let mut frontier = seen.clone();
    for _ in 0..presses {
        frontier = frontier
            .iter()
            .flat_map(|&v| buttons.iter().map(move |b| b.press(v)))
            .collect();
        seen.extend(&frontier);
    }
    seen.iter().sum()
}

fn solve2(input: &str) -> u128 {
    let buttons: Vec<Button> = input
        .split('[')
        .skip(1)
        .filter_map(|s| s.split_once(']').map(|(t, _)| Button::parse(t)))
        .collect();

    let mut seen = HashSet::from([0u128]);
    let mut stack = vec![0u128];
    while let Some(v) = stack.pop() {
        for b in &buttons {
            let w = b.press(v);
            if w <= 9999 && seen.insert(w) {
                stack.push(w);
            }
        }
    }
    seen.iter().sum()
}

fn main() {
    let input = aoc2026::input(5);
    let _ = &input;

    let part1 = solve(&input, 3);
    let part2: u64 = solve2(&input).try_into().unwrap();

    println!("Part 1: {part1}, Part 2: {part2}");
}
