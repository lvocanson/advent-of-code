use crate::PuzzleAnswer;
use std::ops::{Add, AddAssign, Div, Index, IndexMut, Mul, Neg, Rem, Sub};

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Vector {
    pub dx: isize,
    pub dy: isize,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash)]
pub struct DirectionMap<T>([T; Direction::ALL.len()]);

impl Point {
    pub const ORIGIN: Self = Self { x: 0, y: 0 };

    pub const fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }
}

impl Vector {
    pub const ZERO: Self = Self { dx: 0, dy: 0 };
    pub const UP: Self = Self { dx: 0, dy: -1 };
    pub const DOWN: Self = Self { dx: 0, dy: 1 };
    pub const LEFT: Self = Self { dx: -1, dy: 0 };
    pub const RIGHT: Self = Self { dx: 1, dy: 0 };

    pub const fn new(dx: isize, dy: isize) -> Self {
        Self { dx, dy }
    }

    pub const fn manhattan_len(self) -> usize {
        self.dx.unsigned_abs() + self.dy.unsigned_abs()
    }

    pub const fn rotate_clockwise(self) -> Self {
        Self {
            dx: -self.dy,
            dy: self.dx,
        }
    }

    pub const fn rotate_counterclockwise(self) -> Self {
        Self {
            dx: self.dy,
            dy: -self.dx,
        }
    }

    pub const fn flip_horizontally(self) -> Self {
        Self {
            dx: -self.dx,
            dy: self.dy,
        }
    }

    pub const fn flip_vertically(self) -> Self {
        Self {
            dx: self.dx,
            dy: -self.dy,
        }
    }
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

impl PuzzleAnswer for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl Sub for Point {
    type Output = Vector;

    fn sub(self, rhs: Self) -> Self::Output {
        Vector {
            dx: self.x - rhs.x,
            dy: self.y - rhs.y,
        }
    }
}

impl Add<Vector> for Point {
    type Output = Point;

    fn add(self, rhs: Vector) -> Self::Output {
        Point {
            x: self.x + rhs.dx,
            y: self.y + rhs.dy,
        }
    }
}

impl AddAssign<Vector> for Point {
    fn add_assign(&mut self, rhs: Vector) {
        self.x += rhs.dx;
        self.y += rhs.dy;
    }
}

impl Sub<Vector> for Point {
    type Output = Point;

    fn sub(self, rhs: Vector) -> Self::Output {
        Point {
            x: self.x - rhs.dx,
            y: self.y - rhs.dy,
        }
    }
}

impl Add for Vector {
    type Output = Vector;

    fn add(self, rhs: Self) -> Self::Output {
        Vector {
            dx: self.dx + rhs.dx,
            dy: self.dy + rhs.dy,
        }
    }
}

impl Sub for Vector {
    type Output = Vector;

    fn sub(self, rhs: Self) -> Self::Output {
        Vector {
            dx: self.dx - rhs.dx,
            dy: self.dy - rhs.dy,
        }
    }
}

impl Neg for Vector {
    type Output = Vector;

    fn neg(self) -> Self::Output {
        Vector {
            dx: -self.dx,
            dy: -self.dy,
        }
    }
}

impl Mul<isize> for Vector {
    type Output = Vector;

    fn mul(self, rhs: isize) -> Self::Output {
        Vector {
            dx: self.dx * rhs,
            dy: self.dy * rhs,
        }
    }
}

impl Div<isize> for Vector {
    type Output = Vector;

    fn div(self, rhs: isize) -> Self::Output {
        Vector {
            dx: self.dx / rhs,
            dy: self.dy / rhs,
        }
    }
}

impl Rem<isize> for Vector {
    type Output = Vector;

    fn rem(self, rhs: isize) -> Self::Output {
        Vector {
            dx: self.dx % rhs,
            dy: self.dy % rhs,
        }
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
