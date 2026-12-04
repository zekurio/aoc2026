// 2026 AoC Day 4
// https://adventofcode.com/2026/day/4

fn min_instructions(code: &[u8]) -> usize {
    (1..=code.len())
        .find(|&p| {
            // slot[k] = the color that position k of the instruction list must be
            let mut slot = vec![b'?'; p];
            code.iter().enumerate().all(|(i, &c)| {
                if c == b'?' {
                    return true; // wildcard fits anything
                }
                let s = &mut slot[i % p];
                if *s == b'?' {
                    *s = c; // first known color for this slot
                    true
                } else {
                    *s == c // must match what we already locked in
                }
            })
        })
        .unwrap_or(0) // empty line
}

fn main() {
    let input = aoc2026::input(4);

    let part1: usize = input
        .lines()
        .map(|l| min_instructions(l.trim().as_bytes()))
        .sum();

    let big: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let part2 = min_instructions(&big);

    println!("Part 1: {part1}, Part 2: {part2}");
}
