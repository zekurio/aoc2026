// 2026 AoC Day 2
// https://adventofcode.com/2026/day/2

// Waypoint colors in track order; the robot starts on red.
const COLORS: [u8; 6] = *b"roygbv";

fn distance(program: &[u8]) -> u64 {
    // track[0] is the color the robot is standing on.
    let mut track = COLORS;
    let mut total = 0;

    for &target in program {
        // Search from the next waypoint, wrapping around once. `position` is
        // 0-based, so add one to get the number of steps.
        let steps = track
            .iter()
            .cycle()
            .skip(1)
            .take(COLORS.len())
            .position(|&color| color == target)
            .expect("program contains a color that is not on the track")
            + 1;

        total += steps as u64;
        // Bring the target waypoint under the robot.
        track.rotate_left(steps);
    }

    total
}

fn regrouped(program: &[u8]) -> Vec<u8> {
    let mut regrouped = Vec::with_capacity(program.len());

    // Group equal colors, then order the groups backwards around the track
    // (red, violet, blue, ...). This maximizes the distance: every repeat
    // costs a full lap and every color change costs five steps.
    for step_back in 0..COLORS.len() {
        let color = COLORS[(COLORS.len() - step_back) % COLORS.len()];
        regrouped.extend(program.iter().filter(|&&c| c == color));
    }

    regrouped
}

fn main() {
    let input = aoc2026::input(2);
    let program = input.trim().as_bytes();

    let part1 = distance(program);
    let part2 = distance(&regrouped(program));

    println!("Part 1: {part1}, Part 2: {part2}");
}
