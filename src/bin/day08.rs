fn letter(seed: &[u8], mut pos: u64) -> char {
    while pos > seed.len() as u64 {
        // Step n ends at seed length + n(n+1)/2. Work backward through the reversed copy.
        let offset = pos - seed.len() as u64;
        let n = (8 * (offset - 1) + 1).isqrt().div_ceil(2);
        pos = n + (n * (n + 1) / 2 - offset);
    }
    seed[pos as usize - 1] as char
}
fn main() {
    let input = aoc2026::input(8);
    let mut values = input.lines().map(|l| l.split_once(": ").unwrap().1);
    let seed = values.next().unwrap().as_bytes();
    let start: u64 = values.next().unwrap().parse().unwrap();
    let len: u64 = values.next().unwrap().parse().unwrap();
    let password = |s: u64| (s..s + len).map(|p| letter(seed, p)).collect::<String>();
    println!(
        "Part 1: {}, Part 2: {}",
        password(start),
        password(start + 100_000_000_000_000)
    );
}
