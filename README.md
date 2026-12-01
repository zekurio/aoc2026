# Advent of Code 2026 — Rust

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written
while learning Rust.

Each day is a small, self-contained binary in `src/bin/`. Shared helpers live
in `src/lib.rs`; everything else is the puzzle.

## Setup

Needs [Nix](https://nixos.org) with flakes and
[direnv](https://direnv.net) + nix-direnv.

```sh
direnv allow          # builds the dev shell once, then it's cached
rustc --version       # sanity check
```

Grab the puzzle inputs with your session cookie:

```sh
cp .env.example .env  # paste the value of the `session` cookie into AOC_SESSION
direnv reload
```

The cookie is the `session` entry for `adventofcode.com` in your browser's
DevTools (Application → Cookies). `.env` is gitignored.

## Daily loop

```sh
cargo fetch-input 1           # -> inputs/day01.txt (gitignored)
$EDITOR src/bin/day01.rs
cargo run --bin day01
```

On a new day:

```sh
cargo new-day 2               # -> src/bin/day02.rs from templates/day.rs
cargo fetch-input 2
```

## Layout

```
.
├── flake.nix                 # dev shell: pinned rust toolchain + curl
├── rust-toolchain.toml       # stable, clippy, rustfmt, rust-analyzer, rust-src
├── Cargo.toml
├── .cargo/config.toml        # cargo aliases for new-day / fetch-input
├── src/
│   ├── lib.rs                # input loading
│   ├── bin/xtask.rs          # project chores used by the aliases
│   └── bin/day01.rs          # one file per day, single main
├── templates/day.rs          # skeleton used by `cargo new-day`
└── inputs/                   # dayNN.txt (ignored)
```

## Handy commands

```sh
cargo new-day 3                     # scaffold src/bin/day03.rs
cargo fetch-input 3                 # download inputs/day03.txt
cargo run --bin day01               # run the day
cargo run --release --bin day01     # when part 2 is slow
cargo clippy --all-targets          # lints
cargo fmt                           # format
cargo watch -x 'run --bin day01'    # rerun on save
cargo add itertools                 # add a crate
```

## Notes to self

- Inputs are ASCII and end with a newline; `input.lines()` already handles it.
- Each day is a single `main` that prints one line: `Part 1: …, Part 2: …`.
- The standard library docs: <https://doc.rust-lang.org/std/>
- The Rust Book: <https://doc.rust-lang.org/book/>
