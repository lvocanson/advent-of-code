//! Code shared by all the solutions.

#![allow(clippy::missing_errors_doc, clippy::missing_panics_doc)]

/// Expands to the puzzle input of the binary being compiled, as a
/// `&'static str` embedded at compile time.
///
/// The input is `inputs/<binary name>.txt` next to the `Cargo.toml` of the
/// calling crate. The build script downloads it when it is missing.
#[macro_export]
macro_rules! input {
    () => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/inputs/",
            env!("CARGO_BIN_NAME"),
            ".txt"
        ))
    };
}

mod geometry;
mod grid;

pub use geometry::{Direction, Point, Vector};
pub use grid::{Grid, SquareGrid};
