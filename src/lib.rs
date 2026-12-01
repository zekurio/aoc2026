//! Shared plumbing for the Advent of Code 2026 solutions.
//!
//! Each day lives in its own binary at `src/bin/dayNN.rs`, so it can be run
//! on its own:
//!
//! ```sh
//! cargo run --bin day01
//! ```

use std::path::Path;

/// Reads the puzzle input for `day` from `inputs/dayNN.txt`.
///
/// The path is resolved from the crate root, so the binary works no matter
/// which directory it is launched from.
pub fn input(day: u32) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day:02}.txt"));
    std::fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!(
            "failed to read {}: {err}\n\
             Run `cargo fetch-input {day}` (needs AOC_SESSION in .env) to download it.",
            path.display()
        )
    })
}
