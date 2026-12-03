fn main() {
    let input = aoc::input!();
    println!("Straight squares: {}", part_1::get_number_of_squares(input));
    println!("Any squares: {}", part_2::get_number_of_squares(input));
}

mod part_1 {
    use std::num::NonZeroUsize;

    pub fn get_number_of_squares(input: &str) -> usize {
        let mut corners = Vec::<Corner>::new();
        let mut edges = Vec::<Edge>::new();
        let mut triangles = Vec::<Triangle>::new();
        let mut squares = Vec::<Square>::new();

        let mut x = 0;
        let mut y = 0;
        for c in input.chars() {
            match c {
                '#' => {
                    let corner = Corner::new(x, y);
                    for triangle in std::mem::take(&mut triangles) {
                        match triangle.try_extend(&corner) {
                            Ok(s) => squares.push(s),
                            Err(t) => triangles.push(t),
                        }
                    }
                    for edge in std::mem::take(&mut edges) {
                        match edge.try_extend(&corner) {
                            Ok(t) => triangles.push(t),
                            Err(e) => edges.push(e),
                        }
                    }
                    corners
                        .iter()
                        .flat_map(|c| Edge::try_from(c, &corner))
                        .for_each(|e| edges.push(e));
                    corners.push(corner);
                    x += 1;
                }
                '\n' => {
                    corners = vec![];
                    x = 0;
                    y += 1;
                }
                _ => {
                    x += 1;
                }
            }
        }

        squares.len()
    }

    #[derive(Clone, Eq, PartialEq)]
    struct Corner {
        x: usize,
        y: usize,
    }

    #[derive(Clone, Eq, PartialEq)]
    struct Edge(Square);

    #[derive(Clone, Eq, PartialEq)]
    struct Triangle(Square);

    #[derive(Clone, Eq, PartialEq)]
    struct Square {
        top_left: Corner,
        size: NonZeroUsize,
    }

    impl Corner {
        fn new(x: usize, y: usize) -> Self {
            Self { x, y }
        }
    }

    impl Edge {
        fn try_from(left: &Corner, right: &Corner) -> Option<Self> {
            if left.y == right.y {
                let size = NonZeroUsize::new(right.x.saturating_sub(left.x))?;
                Some(Edge(Square {
                    top_left: left.clone(),
                    size,
                }))
            } else {
                None
            }
        }

        fn try_extend(self, corner: &Corner) -> Result<Triangle, Self> {
            if self.0.bottom_left() == *corner {
                Ok(Triangle(self.0))
            } else {
                Err(self)
            }
        }
    }

    impl Triangle {
        fn try_extend(self, corner: &Corner) -> Result<Square, Self> {
            if self.0.bottom_right() == *corner {
                Ok(self.0)
            } else {
                Err(self)
            }
        }
    }

    impl Square {
        pub fn top_left(&self) -> Corner {
            self.top_left.clone()
        }

        #[allow(dead_code)]
        pub fn top_right(&self) -> Corner {
            let mut corner = self.top_left();
            corner.x += self.size.get();
            corner
        }

        pub fn bottom_left(&self) -> Corner {
            let mut corner = self.top_left();
            corner.y += self.size.get();
            corner
        }

        pub fn bottom_right(&self) -> Corner {
            let mut corner = self.top_left();
            corner.x += self.size.get();
            corner.y += self.size.get();
            corner
        }
    }
}

mod part_2 {
    use std::collections::HashMap;

    pub fn get_number_of_squares(input: &str) -> usize {
        let mut corners = Vec::<Corner>::new();
        let mut edges = HashMap::<Corner, Vec<Edge>>::new();
        let mut triangles = HashMap::<Corner, Vec<Triangle>>::new();

        let mut x = 0;
        let mut y = 0;
        let mut squares = 0;
        for c in input.chars() {
            match c {
                '#' => {
                    let corner = Corner::new(x, y);
                    if let Some(triangles) = triangles.get_mut(&corner) {
                        for triangle in std::mem::take(triangles) {
                            match triangle.try_extend(corner) {
                                Ok(_) => squares += 1,
                                Err(t) => triangles.push(t),
                            }
                        }
                    }

                    if let Some(edges) = edges.get_mut(&corner) {
                        for edge in std::mem::take(edges) {
                            match edge.try_extend(corner) {
                                Ok(t) => {
                                    triangles.entry(t.0.fourth().unwrap()).or_default().push(t)
                                }
                                Err(e) => edges.push(e),
                            }
                        }
                    }

                    corners
                        .iter()
                        .flat_map(|c| Edge::try_from(*c, corner))
                        .for_each(|e| edges.entry(e.0.third().unwrap()).or_default().push(e));
                    corners.push(corner);
                    x += 1;
                }
                '\n' => {
                    x = 0;
                    y += 1;
                }
                _ => {
                    x += 1;
                }
            }
        }

        squares
    }

    #[derive(Copy, Clone, Eq, PartialEq, Hash)]
    struct Corner {
        x: usize,
        y: usize,
    }

    #[derive(Clone, Eq, PartialEq)]
    struct Edge(Square);

    #[derive(Clone, Eq, PartialEq)]
    struct Triangle(Square);

    #[derive(Clone, Eq, PartialEq)]
    struct Square {
        first: Corner,
        second: Corner,
    }

    impl Corner {
        fn new(x: usize, y: usize) -> Self {
            Self { x, y }
        }
    }

    impl Edge {
        fn try_from(first: Corner, second: Corner) -> Option<Self> {
            if first != second {
                Some(Edge(Square { first, second })).filter(|e| e.0.fourth().is_some())
            } else {
                None
            }
        }

        fn try_extend(self, corner: Corner) -> Result<Triangle, Self> {
            if self.0.third() == Some(corner) {
                Ok(Triangle(self.0))
            } else {
                Err(self)
            }
        }
    }

    impl Triangle {
        fn try_extend(self, corner: Corner) -> Result<Square, Self> {
            if self.0.fourth() == Some(corner) {
                Ok(self.0)
            } else {
                Err(self)
            }
        }
    }

    impl Square {
        pub fn first(&self) -> Corner {
            self.first
        }

        pub fn second(&self) -> Corner {
            self.second
        }

        pub fn third(&self) -> Option<Corner> {
            let (dx, dy) = self.first_to_second();
            if dx.is_positive() {
                Some(Corner {
                    x: self.first().x.checked_sub(dy)?,
                    y: self.first().y.checked_add_signed(dx)?,
                })
            } else {
                Some(Corner {
                    x: self.first().x.checked_add(dy)?,
                    y: self.first().y.checked_sub_signed(dx)?,
                })
            }
        }

        pub fn fourth(&self) -> Option<Corner> {
            let (dx2, dy2) = self.first_to_second();
            let (dx3, dy3) = self.first_to_third()?;
            Some(Corner {
                x: self.first().x.checked_add_signed(dx2 + dx3)?,
                y: self.first().y.checked_add(dy2 + dy3)?,
            })
        }

        fn first_to_second(&self) -> (isize, usize) {
            (
                self.second().x.checked_signed_diff(self.first().x).unwrap(),
                self.second().y - self.first().y,
            )
        }

        fn first_to_third(&self) -> Option<(isize, usize)> {
            let third = self.third()?;
            Some((
                third.x.checked_signed_diff(self.first().x).unwrap(),
                third.y - self.first().y,
            ))
        }
    }
}
#[cfg(test)]
mod tests_part_1 {
    use super::part_1::*;

    #[test]
    fn one_square_corners() {
        let map = "\
#...#
.....
.....
.....
#...#";
        assert_eq!(get_number_of_squares(map), 1);
    }

    #[test]
    fn one_square_offset() {
        let map = "\
.#..#
.....
.....
.#..#
.....";
        assert_eq!(get_number_of_squares(map), 1);
    }

    #[test]
    fn one_square_adjacent() {
        let map = "\
.....
.....
.##..
.##..
.....";
        assert_eq!(get_number_of_squares(map), 1);
    }

    #[test]
    fn one_square_noisy() {
        let map = "\
#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(get_number_of_squares(map), 1);
    }

    #[test]
    fn two_squares_nested() {
        let map = "\
#..#
.##.
.##.
#..#";
        assert_eq!(get_number_of_squares(map), 2);
    }

    #[test]
    fn two_squares_sharing_corner() {
        let map = "\
#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(get_number_of_squares(map), 2);
    }

    #[test]
    fn two_squares_shifted() {
        let map = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(get_number_of_squares(map), 2);
    }

    #[test]
    fn two_squares_scattered() {
        let map = "\
.##..
.##.#
.....
#.##.
..##.";
        assert_eq!(get_number_of_squares(map), 2);
    }

    #[test]
    fn five_squares_grid() {
        let map = "\
#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(get_number_of_squares(map), 5);
    }

    #[test]
    fn thirty_squares_full() {
        let map = "\
#####
#####
#####
#####
#####";
        assert_eq!(get_number_of_squares(map), 30);
    }
}

#[cfg(test)]
mod tests_part_2 {
    use super::part_2::*;

    #[test]
    fn one_square_corners() {
        let map = "\
#...#
.....
.....
.....
#...#";
        assert_eq!(get_number_of_squares(map), 1);
    }

    #[test]
    fn one_square_tilted() {
        let map = "\
.#...
....#
.....
#....
...#.";
        assert_eq!(get_number_of_squares(map), 1);
    }

    #[test]
    fn one_square_diamond() {
        let map = "\
..#..
.....
#...#
.....
..#..";
        assert_eq!(get_number_of_squares(map), 1);
    }

    #[test]
    fn one_square_tilted_large() {
        let map = "\
....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!(get_number_of_squares(map), 1);
    }

    #[test]
    fn six_squares_grid() {
        let map = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(get_number_of_squares(map), 6);
    }

    #[test]
    fn six_squares_tilted_grid() {
        let map = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(get_number_of_squares(map), 6);
    }

    #[test]
    fn five_squares_noisy() {
        let map = "\
#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(get_number_of_squares(map), 5);
    }

    #[test]
    fn squares_full() {
        let map = "\
#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(get_number_of_squares(map), 196);
    }
}
