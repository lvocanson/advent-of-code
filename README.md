# Advent of Code

My solutions to the [Advent of Code](https://adventofcode.com) puzzles, in Rust.

## Layout

One binary per puzzle, named `<year>-<day>`.

```text
├── aoc/                   # code shared by all the solutions (`aoc::main!, utilities)
├── build.rs               # downloads the missing puzzle inputs
├── inputs/                # personal puzzle inputs, not versioned
│   └── 2015-01.txt
└── src/bin/
    ├── 2015-01.rs         # a puzzle in a single file
    └── 2026-12/main.rs    # or in a folder, when it is split into modules
```

## Running a puzzle

```bash
cargo solve 2015-01        # alias for `cargo run --release --bin`
```

Each binary passes the functions solving its parts to `aoc::main!`, which runs each of them on the input and prints its answer along with its run time.

The examples from the puzzle statement are used as tests:

```bash
cargo test --bin 2015-01
```

## Puzzle inputs

`aoc::main!` embeds the input at compile time from `inputs/<year>-<day>.txt` (through `aoc::input!`), so a puzzle does not compile until its input is saved there.

The build downloads the missing input of every `src/bin/<year>-<day>.rs` or `src/bin/<year>-<day>/main.rs`.
It reads the `session` cookie of your adventofcode.com login from either:

- the `AOC_SESSION` environment variable,
- a `.aoc-session` file at the root of the repository (not versioned).

Without the cookie, the build prints a warning, and the missing inputs have to be saved by hand.
