use crate::Vector;
use std::ops::{Index, IndexMut, Neg};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];

    pub const fn to_unit_vector(self) -> Vector {
        match self {
            Self::Up => Vector::UP,
            Self::Down => Vector::DOWN,
            Self::Left => Vector::LEFT,
            Self::Right => Vector::RIGHT,
        }
    }

    pub const fn rev(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    pub const fn others(self) -> [Self; 3] {
        match self {
            Self::Up => [Self::Down, Self::Left, Self::Right],
            Self::Down => [Self::Up, Self::Left, Self::Right],
            Self::Left => [Self::Up, Self::Down, Self::Right],
            Self::Right => [Self::Up, Self::Down, Self::Left],
        }
    }

    pub const fn is_vertical(self) -> bool {
        match self {
            Direction::Up | Direction::Down => true,
            Direction::Left | Direction::Right => false,
        }
    }

    pub const fn is_horizontal(self) -> bool {
        !self.is_vertical()
    }
}

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash)]
pub struct DirectionMap<T>([T; Direction::ALL.len()]);

impl<T> DirectionMap<T> {
    pub const fn new(map: [T; Direction::ALL.len()]) -> Self {
        Self(map)
    }

    pub const fn splat(value: T) -> Self
    where
        T: Copy,
    {
        Self([value; Direction::ALL.len()])
    }

    pub fn from_fn(mut f: impl FnMut(Direction) -> T) -> Self {
        Self(Direction::ALL.map(&mut f))
    }
}

impl From<Direction> for Vector {
    fn from(value: Direction) -> Self {
        value.to_unit_vector()
    }
}

impl TryFrom<Vector> for Direction {
    type Error = Vector;

    fn try_from(vector: Vector) -> Result<Self, Self::Error> {
        Direction::ALL
            .into_iter()
            .find(|&d| Vector::from(d) == vector)
            .ok_or(vector)
    }
}

impl Neg for Direction {
    type Output = Direction;

    fn neg(self) -> Self::Output {
        self.rev()
    }
}

impl<T> Index<Direction> for DirectionMap<T> {
    type Output = T;

    fn index(&self, index: Direction) -> &Self::Output {
        &self.0[index as usize]
    }
}

impl<T> IndexMut<Direction> for DirectionMap<T> {
    fn index_mut(&mut self, index: Direction) -> &mut Self::Output {
        &mut self.0[index as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_matches_discriminants() {
        for (i, d) in Direction::ALL.into_iter().enumerate() {
            assert_eq!(d as usize, i);
        }
    }
}
