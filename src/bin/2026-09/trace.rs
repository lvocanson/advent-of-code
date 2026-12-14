use aoc::Direction;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Trace {
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

impl Trace {
    pub fn base_print_time(self) -> usize {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::BelowRight => 5,
            Trace::BelowLeft => 7,
            Trace::AboveRight => 11,
            Trace::AboveLeft => 13,
        }
    }

    pub fn from_directions(first: Direction, second: Direction) -> Option<Self> {
        use Direction::{Down, Left, Right, Up};
        match (first, second) {
            (Up, Down) | (Down, Up) => Some(Trace::Vertical),
            (Left, Right) | (Right, Left) => Some(Trace::Horizontal),
            (Down, Right) | (Right, Down) => Some(Trace::BelowRight),
            (Down, Left) | (Left, Down) => Some(Trace::BelowLeft),
            (Up, Right) | (Right, Up) => Some(Trace::AboveRight),
            (Up, Left) | (Left, Up) => Some(Trace::AboveLeft),
            _ => None, // first == second
        }
    }

    pub fn directions(self) -> [Direction; 2] {
        match self {
            Trace::Vertical => [Direction::Up, Direction::Down],
            Trace::Horizontal => [Direction::Left, Direction::Right],
            Trace::BelowRight => [Direction::Down, Direction::Right],
            Trace::BelowLeft => [Direction::Down, Direction::Left],
            Trace::AboveRight => [Direction::Up, Direction::Right],
            Trace::AboveLeft => [Direction::Up, Direction::Left],
        }
    }
}
