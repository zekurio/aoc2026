//! Project chores: `cargo new-day <n>` and `cargo fetch-input <n>`.

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let command = args.next().ok_or_else(usage)?;
    let day = args.next().ok_or_else(usage)?;
    let n = parse_day(&day)?;

    match command.as_str() {
        "new-day" => new_day(n),
        "fetch-input" => fetch_input(n),
        _ => Err(usage()),
    }
}

fn usage() -> String {
    "usage:\n  cargo new-day <day 1-25>\n  cargo fetch-input <day 1-25>".to_string()
}

fn parse_day(arg: &str) -> Result<u32, String> {
    let n: u32 = arg
        .parse()
        .map_err(|_| format!("'{arg}' is not a day number"))?;
    if !(1..=25).contains(&n) {
        return Err("day must be between 1 and 25".to_string());
    }
    Ok(n)
}

fn new_day(n: u32) -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let file = root.join(format!("src/bin/day{n:02}.rs"));

    if file.exists() {
        return Err(format!("{} already exists", relative(&file)));
    }

    let template = fs::read_to_string(root.join("templates/day.rs"))
        .map_err(|err| format!("failed to read template: {err}"))?;
    let source = template.replace("DAY_NUMBER", &n.to_string());

    fs::create_dir_all(root.join("src/bin"))
        .map_err(|err| format!("failed to create src/bin: {err}"))?;
    fs::write(&file, source)
        .map_err(|err| format!("failed to write {}: {err}", relative(&file)))?;

    println!("created {}", relative(&file));
    println!("next: cargo fetch-input {n}");
    Ok(())
}

fn fetch_input(n: u32) -> Result<(), String> {
    let session = env::var("AOC_SESSION").map_err(|_| {
        "AOC_SESSION is not set. Put it in .env (see .env.example) and run 'direnv reload'."
            .to_string()
    })?;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = root.join(format!("inputs/day{n:02}.txt"));

    if fs::metadata(&out).is_ok_and(|meta| meta.len() > 0) {
        println!("{} already exists, leaving it alone", relative(&out));
        return Ok(());
    }

    fs::create_dir_all(root.join("inputs"))
        .map_err(|err| format!("failed to create inputs: {err}"))?;

    let url = format!("https://adventofcode.com/2026/day/{n}/input");
    let status = Command::new("curl")
        .arg("--fail")
        .arg("--silent")
        .arg("--show-error")
        .arg("--compressed")
        .arg("--user-agent")
        .arg("aoc2026 (github.com/zekurio)")
        .arg("--cookie")
        .arg(format!("session={session}"))
        .arg(&url)
        .arg("--output")
        .arg(&out)
        .status()
        .map_err(|err| format!("failed to run curl: {err}"))?;

    if !status.success() {
        return Err(format!("curl failed with {status}"));
    }

    println!("saved {}", relative(&out));
    Ok(())
}

fn relative(path: &Path) -> String {
    path.strip_prefix(env!("CARGO_MANIFEST_DIR"))
        .unwrap_or(path)
        .display()
        .to_string()
}
