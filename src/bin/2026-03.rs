use std::collections::HashSet;
use std::ops::Deref;

fn main() {
    let input = aoc::input!();
    println!("Straight: {}", get_number_of_straight_squares(input));
    println!("Squares: {}", get_number_of_squares(input));
}

fn get_number_of_straight_squares(input: &str) -> usize {
    let corners = parse_corners(input);
    let squares = find_squares(&corners);
    squares.iter().filter(|s| s.is_straight()).count()
}

fn get_number_of_squares(input: &str) -> usize {
    let corners = parse_corners(input);
    let squares = find_squares(&corners);
    squares.len()
}

fn parse_corners(input: &str) -> HashSet<Corner> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(x, _)| Corner {
                    x: x as i32,
                    y: y as i32,
                })
        })
        .collect()
}

fn find_squares(corners: &HashSet<Corner>) -> Vec<Square> {
    let mut squares = HashSet::new();
    for a in corners {
        for b in corners {
            let s = Square::new(*a, *b);
            if a != b && s.iter().all(|c| corners.contains(c)) {
                squares.insert(s);
            }
        }
    }
    squares.into_iter().collect()
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
struct Corner {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Eq, PartialEq, Hash)]
struct Square([Corner; 4]);

impl Square {
    fn new(a: Corner, b: Corner) -> Self {
        let rot_vx = -(b.y - a.y);
        let rot_vy = b.x - a.x;
        let mut s = Square([
            a,
            b,
            Corner {
                x: b.x + rot_vx,
                y: b.y + rot_vy,
            },
            Corner {
                x: a.x + rot_vx,
                y: a.y + rot_vy,
            },
        ]);
        s.0.sort_unstable();
        s
    }

    fn is_straight(&self) -> bool {
        self[0].x == self[1].x || self[0].y == self[1].y
    }
}

impl Deref for Square {
    type Target = [Corner; 4];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_one_square_corners() {
        let map = "\
#...#
.....
.....
.....
#...#";
        assert_eq!(get_number_of_straight_squares(map), 1);
    }

    #[test]
    fn straight_one_square_offset() {
        let map = "\
.#..#
.....
.....
.#..#
.....";
        assert_eq!(get_number_of_straight_squares(map), 1);
    }

    #[test]
    fn straight_one_square_adjacent() {
        let map = "\
.....
.....
.##..
.##..
.....";
        assert_eq!(get_number_of_straight_squares(map), 1);
    }

    #[test]
    fn straight_one_square_noisy() {
        let map = "\
#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(get_number_of_straight_squares(map), 1);
    }

    #[test]
    fn straight_two_squares_nested() {
        let map = "\
#..#
.##.
.##.
#..#";
        assert_eq!(get_number_of_straight_squares(map), 2);
    }

    #[test]
    fn straight_two_squares_sharing_corner() {
        let map = "\
#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(get_number_of_straight_squares(map), 2);
    }

    #[test]
    fn straight_two_squares_shifted() {
        let map = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(get_number_of_straight_squares(map), 2);
    }

    #[test]
    fn straight_two_squares_scattered() {
        let map = "\
.##..
.##.#
.....
#.##.
..##.";
        assert_eq!(get_number_of_straight_squares(map), 2);
    }

    #[test]
    fn straight_five_squares_grid() {
        let map = "\
#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(get_number_of_straight_squares(map), 5);
    }

    #[test]
    fn straight_thirty_squares_full() {
        let map = "\
#####
#####
#####
#####
#####";
        assert_eq!(get_number_of_straight_squares(map), 30);
    }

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
