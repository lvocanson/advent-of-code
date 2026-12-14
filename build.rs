//! Downloads the input of every `src/bin/YYYY-DD.rs` that is not yet saved as
//! `inputs/YYYY-DD.txt`, so `aoc::input!()` can embed it at compile time.
//!
//! The session cookie is read from the `AOC_SESSION` environment variable, or
//! from the `.aoc-session` file at the root of the repository.
//!
//! Download problems are reported as build warnings. The binary of a day whose
//! input is still missing then fails to compile; the other days are unaffected.

use std::path::{Path, PathBuf};
use std::{env, fs};

const USER_AGENT: &str = "https://github.com/lvocanson/advent-of-code";

struct Puzzle {
    year: u16,
    day: u8,
    input: PathBuf,
}

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let bin_dir = root.join("src").join("bin");

    println!("cargo::rerun-if-changed={}", bin_dir.display());
    println!("cargo::rerun-if-env-changed=AOC_SESSION");

    let mut missing = Vec::new();
    for puzzle in puzzles(&bin_dir, &root.join("inputs")) {
        // Cargo reruns the script on every build while a watched file is
        // missing, so a failed download is retried on the next build.
        println!("cargo::rerun-if-changed={}", puzzle.input.display());
        if !puzzle.input.exists() {
            missing.push(puzzle);
        }
    }
    if missing.is_empty() {
        return;
    }

    let Some(session) = session(&root) else {
        for Puzzle { year, day, input } in missing {
            println!(
                "cargo::warning=missing {year} day {day} input: set AOC_SESSION or create `.aoc-session` to download it, or save it as {}",
                input.display()
            );
        }
        return;
    };

    for Puzzle { year, day, input } in missing {
        let saved = download(year, day, &session)
            .map_err(|err| err.to_string())
            .and_then(|text| save(&input, &text).map_err(|err| err.to_string()));
        if let Err(err) = saved {
            println!(
                "cargo::warning=could not download {year} day {day} input: {err} (is the session cookie still valid?)"
            );
            // Do not keep hitting the server with a session that does not work.
            break;
        }
    }
}

/// The puzzles that have a `YYYY-DD.rs` or `YYYY-DD/main.rs` file in `bin_dir`, in order.
fn puzzles(bin_dir: &Path, inputs_dir: &Path) -> Vec<Puzzle> {
    let Ok(entries) = fs::read_dir(bin_dir) else {
        return Vec::new();
    };
    let mut puzzles: Vec<Puzzle> = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let file_name = entry.file_name().into_string().ok()?;
            let name = match file_name.strip_suffix(".rs") {
                Some(name) => name,
                None if entry.path().join("main.rs").is_file() => &file_name,
                None => return None,
            };
            let (year, day) = name.split_once('-')?;
            Some(Puzzle {
                year: year.parse().ok()?,
                day: day.parse().ok()?,
                input: inputs_dir.join(format!("{name}.txt")),
            })
        })
        .collect();
    puzzles.sort_unstable_by_key(|puzzle| (puzzle.year, puzzle.day));
    puzzles
}

fn session(root: &Path) -> Option<String> {
    env::var("AOC_SESSION")
        .ok()
        .or_else(|| fs::read_to_string(root.join(".aoc-session")).ok())
        .map(|session| session.trim().to_owned())
        .filter(|session| !session.is_empty())
}

fn download(year: u16, day: u8, session: &str) -> Result<String, ureq::Error> {
    ureq::get(format!("https://adventofcode.com/{year}/day/{day}/input"))
        .header("Cookie", format!("session={session}"))
        .header("User-Agent", USER_AGENT)
        .call()?
        .body_mut()
        .read_to_string()
}

fn save(path: &Path, input: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, input)
}
