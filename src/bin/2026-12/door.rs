use aoc::Direction;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct Door {
    direction: Direction,
    index: usize, // from top or left
}

impl Door {
    pub fn new(direction: Direction, index: usize) -> Self {
        Self { direction, index }
    }

    pub fn direction(self) -> Direction {
        self.direction
    }

    pub fn index(self) -> usize {
        self.index
    }

    pub fn opposite(self) -> Self {
        Self::new(self.direction.rev(), self.index)
    }
}
