use crate::PuzzleAnswer;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Rem, Sub};

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

impl Point {
    pub const ORIGIN: Self = Self { x: 0, y: 0 };

    pub const fn new(x: isize, y: isize) -> Self {
        Self { x, y }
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
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Vector {
    pub dx: isize,
    pub dy: isize,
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

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Hash)]
pub struct Rect {
    min: Point,
    max: Point,
}

impl Rect {
    pub const fn new() -> Self {
        Self {
            min: Point::ORIGIN,
            max: Point::ORIGIN,
        }
    }

    pub fn from_min_max(min: Point, max: Point) -> Self {
        if min.x < max.x && min.y < max.y {
            Self { min, max }
        } else {
            Self::new()
        }
    }

    pub fn from_min_max_inclusive(min: Point, max: Point) -> Self {
        Self::from_min_max(min, max + Vector::new(1, 1))
    }

    pub fn bounding(points: impl IntoIterator<Item = Point>) -> Self {
        let mut points = points.into_iter();
        let Some(first) = points.next() else {
            return Self::new();
        };
        let (min, max) = points.fold((first, first), |(min, max), p| {
            (
                Point::new(min.x.min(p.x), min.y.min(p.y)),
                Point::new(max.x.max(p.x), max.y.max(p.y)),
            )
        });
        Self::from_min_max_inclusive(min, max)
    }

    pub fn width(self) -> usize {
        usize::try_from(self.max.x - self.min.x).unwrap_or(0)
    }

    pub fn height(self) -> usize {
        usize::try_from(self.max.y - self.min.y).unwrap_or(0)
    }

    pub fn area(self) -> usize {
        self.width() * self.height()
    }

    pub fn extent(self) -> Vector {
        self.max - self.min
    }

    pub fn corners(self) -> [Point; 4] {
        debug_assert!(!self.is_empty());
        let extent = self.extent();
        [
            self.min,
            self.min + Vector::new(extent.dx - 1, 0),
            self.min + Vector::new(extent.dx - 1, extent.dy - 1),
            self.min + Vector::new(0, extent.dy - 1),
        ]
    }

    pub fn is_empty(self) -> bool {
        self.min == self.max
    }

    pub fn intersection(self, other: Self) -> Self {
        Self::from_min_max(
            Point::new(self.min.x.max(other.min.x), self.min.y.max(other.min.y)),
            Point::new(self.max.x.min(other.max.x), self.max.y.min(other.max.y)),
        )
    }

    pub fn points(self) -> impl Iterator<Item = Point> {
        (self.min.y..self.max.y)
            .flat_map(move |y| (self.min.x..self.max.x).map(move |x| Point::new(x, y)))
    }
}

impl From<Point> for Rect {
    fn from(value: Point) -> Self {
        Self {
            min: value,
            max: value + Vector::new(1, 1),
        }
    }
}
