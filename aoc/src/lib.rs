//! Code shared by all the solutions.

#![allow(clippy::missing_errors_doc, clippy::missing_panics_doc)]

pub mod framework;
mod geometry;
mod grid;

pub use framework::PuzzleAnswer;
pub use geometry::{Direction, DirectionMap, Point, Vector};
pub use grid::{Grid, SquareGrid};
