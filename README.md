# Advent of Code

My solutions to the [Advent of Code](https://adventofcode.com) puzzles, in Rust.

## Layout

One binary per puzzle, named `<year>-<day>`.

```
├── build.rs               # downloads the missing puzzle inputs
├── aoc/                   # code shared by all the solutions (`aoc::input!()`, utilities)
├── inputs/                # personal puzzle inputs, not versioned
│   └── 2015-01.txt
└── src/bin/
    └── 2015-01.rs         # one file per puzzle
```

## Running a puzzle

```bash
cargo run --release --bin 2015-01
```

The examples from the puzzle statement are used as tests:

```bash
cargo test --bin 2015-01
```

## Puzzle inputs

`aoc::input!()` embeds the input of the current binary at compile time, from `inputs/<binary name>.txt`.

The build downloads the input of every `src/bin/YYYY-DD.rs` that is not saved there yet.
It needs the value of the `session` cookie of your adventofcode.com login, either in the `AOC_SESSION` environment
variable or in a `.aoc-session` file at the root of the repository (not versioned).

Without it, the build prints a warning and the binary of that puzzle does not compile until its input is saved by hand.
