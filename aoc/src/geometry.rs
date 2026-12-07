use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub};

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
    pub const RIGHT: Self = Self { dx: 1, dy: 0 };
    pub const LEFT: Self = Self { dx: -1, dy: 0 };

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
