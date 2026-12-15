use crate::{Direction, Point};
use std::fmt::{Debug, Display, Formatter};
use std::num::NonZeroUsize;
use std::ops::{Deref, Index, IndexMut, Not};
use std::str::FromStr;
use std::{fmt, slice};

#[derive(Clone, Eq, PartialEq, Hash)]
pub struct Grid<T> {
    tiles: Box<[T]>,
    width: usize,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum GridParsingError<E> {
    NotRectangular,
    ParseError(E),
}

impl<T> Grid<T> {
    pub fn from_elem(elem: T, width: NonZeroUsize, height: NonZeroUsize) -> Self
    where
        T: Clone,
    {
        let mut tiles = vec![];
        tiles.resize(width.get() * height.get(), elem);
        Self {
            tiles: tiles.into(),
            width: width.get(),
        }
    }

    pub fn parse(input: &str) -> Result<Self, GridParsingError<T::Error>>
    where
        T: TryFrom<char>,
    {
        Self::parse_tiles(input, |_, c| c.try_into())
    }

    pub fn parse_tiles<E>(
        input: &str,
        mut parse_tile: impl FnMut(usize, char) -> Result<T, E>,
    ) -> Result<Self, GridParsingError<E>> {
        let mut lines = input.lines();
        let first = lines.next().unwrap_or("");
        let width = first.len(); // Assumes ASCII

        let mut tiles = Vec::with_capacity(input.len());
        for line in std::iter::once(first).chain(lines) {
            if line.len() != width {
                return Err(GridParsingError::NotRectangular);
            }
            for c in line.chars() {
                let index = tiles.len();
                tiles.push(parse_tile(index, c).map_err(GridParsingError::ParseError)?);
            }
        }

        Ok(Self {
            tiles: tiles.into(),
            width,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.size().checked_div(self.width()).unwrap_or(0)
    }

    pub fn size(&self) -> usize {
        self.tiles.len()
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        self.tiles.get(index)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.tiles.get_mut(index)
    }

    pub fn index_to_point(&self, index: usize) -> Point {
        let x = isize::try_from(index % self.width()).expect("grid is a huge single line");
        let y = isize::try_from(index / self.width()).expect("grid is a huge single column");
        Point::new(x, y)
    }

    pub fn point_to_index(&self, point: Point) -> Option<usize> {
        let x = usize::try_from(point.x).ok()?;
        let y = usize::try_from(point.y).ok()?;
        let index = x + y * self.width();
        (x < self.width() && index < self.size()).then_some(index)
    }

    pub fn neighbour(&self, point: Point, direction: Direction) -> Option<Point> {
        let neighbour = point + direction.into();
        self.point_to_index(neighbour).map(|_| neighbour)
    }

    pub fn neighbour_index(&self, index: usize, direction: Direction) -> Option<usize> {
        let width = self.width();
        match direction {
            Direction::Up => index.checked_sub(width),
            Direction::Down => Some(index + width).filter(|&i| i < self.size()),
            Direction::Left => index.is_multiple_of(width).not().then(|| index - 1),
            Direction::Right => (index + 1).is_multiple_of(width).not().then(|| index + 1),
        }
    }

    pub fn iter(&self) -> slice::Iter<'_, T> {
        self.tiles.iter()
    }

    pub fn iter_mut(&mut self) -> slice::IterMut<'_, T> {
        self.tiles.iter_mut()
    }

    pub fn lines(&self) -> slice::ChunksExact<'_, T> {
        self.tiles.chunks_exact(self.width())
    }

    pub fn lines_mut(&mut self) -> slice::ChunksExactMut<'_, T> {
        self.tiles.chunks_exact_mut(self.width())
    }
}

impl<T> Index<usize> for Grid<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        &self.tiles[index]
    }
}

impl<T> IndexMut<usize> for Grid<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.tiles[index]
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    fn index(&self, index: Point) -> &Self::Output {
        &self.tiles[self.point_to_index(index).unwrap()]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self.tiles[self.point_to_index(index).unwrap()]
    }
}

impl<'a, T> IntoIterator for &'a Grid<T> {
    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Grid<T> {
    type Item = &'a mut T;
    type IntoIter = slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<T> IntoIterator for Grid<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.tiles.into_iter()
    }
}

impl<T: TryFrom<char>> FromStr for Grid<T> {
    type Err = GridParsingError<T::Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl<T: Copy + Into<char>> Display for Grid<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for line in self.lines() {
            for tile in line {
                write!(f, "{}", (*tile).into())?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl<T: Debug> Debug for Grid<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.lines()).finish()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct SquareGrid<T>(Grid<T>);

impl<T> TryFrom<Grid<T>> for SquareGrid<T> {
    type Error = Grid<T>;
    fn try_from(grid: Grid<T>) -> Result<Self, Self::Error> {
        if grid.width() == grid.height() {
            Ok(Self(grid))
        } else {
            Err(grid)
        }
    }
}

impl<T> Deref for SquareGrid<T> {
    type Target = Grid<T>;
    fn deref(&self) -> &Grid<T> {
        &self.0
    }
}
