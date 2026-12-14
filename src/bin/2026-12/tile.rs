#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Tile {
    Wall,
    EmptySpace,
}

impl Tile {
    pub fn is_walkable(self) -> bool {
        match self {
            Tile::Wall => false,
            Tile::EmptySpace => true,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Wall),
            '.' => Ok(Self::EmptySpace),
            _ => Err(()),
        }
    }
}
