use aoc::{Direction, Point};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

fn main() {
    let input = aoc::input!();
    println!(
        "Product: {}",
        get_map_product_of_numbers_of_shelter_instructions(input)
    );
    println!(
        "Broadcast product: {}",
        get_map_product_of_numbers_of_broadcast_shelter_instructions(input)
    );
}

fn parse_map(input: &str) -> Map {
    let mut paths = vec![];
    let mut robots = vec![];
    let mut shelters = vec![];
    let mut regions = vec![];

    for (y, line) in input.lines().enumerate() {
        if line.is_empty() {
            regions.push(Region::new(&paths, &robots, &shelters).expect("invalid input"));
            paths = vec![];
            robots = vec![];
            shelters = vec![];
        }

        for (x, c) in line.chars().enumerate() {
            let point = Point::new(x.cast_signed(), y.cast_signed());
            match c {
                '.' => paths.push(point),
                '#' => {} // wall
                '@' => robots.push(point),
                'S' => shelters.push(point),
                _ => panic!("invalid char"),
            }
        }
    }

    regions.push(Region::new(&paths, &robots, &shelters).expect("invalid input"));
    Map(regions.into())
}

fn get_map_product_of_numbers_of_shelter_instructions(input: &str) -> usize {
    parse_map(input).product_of_numbers_of_shelter_instructions()
}

fn get_map_product_of_numbers_of_broadcast_shelter_instructions(input: &str) -> usize {
    parse_map(input).product_of_numbers_of_broadcast_shelter_instructions()
}

#[derive(Clone)]
struct PathNode {
    neighbours: [Option<usize>; Direction::ALL.len()],
    distance: usize,
    to_shelter: Option<Direction>,
}

struct Area {
    path: Box<[PathNode]>,
    robot: usize,
}

struct Region(Box<[Area]>);
struct Map(Box<[Region]>);

impl Area {
    fn robot(&self) -> usize {
        self.robot
    }

    fn try_move(&self, index: usize, direction: Direction) -> usize {
        self.neighbour(index, direction).unwrap_or(index)
    }

    fn neighbour(&self, index: usize, direction: Direction) -> Option<usize> {
        self.path[index].neighbours[direction as usize]
    }

    fn distance_to_shelter(&self, index: usize) -> usize {
        self.path[index].distance
    }

    fn to_shelter(&self, index: usize) -> Option<Direction> {
        self.path[index].to_shelter
    }

    fn shelter_instructions(&self, mut index: usize) -> impl Iterator<Item = Direction> {
        std::iter::from_fn(move || match self.to_shelter(index) {
            Some(dir) => {
                index = self
                    .neighbour(index, dir)
                    .expect("dir should be a valid direction");
                Some(dir)
            }
            None => None,
        })
    }

    fn robot_shelter_instructions(&self) -> impl Iterator<Item = Direction> {
        self.shelter_instructions(self.robot)
    }
}

impl Region {
    fn new(paths: &[Point], robots: &[Point], shelters: &[Point]) -> Option<Self> {
        let paths: HashSet<Point> = paths
            .iter()
            .chain(robots)
            .chain(shelters)
            .copied()
            .collect();

        let mut areas = vec![];
        for &shelter in shelters {
            let mut points = vec![shelter];
            let mut nodes = HashMap::<Point, PathNode>::new();
            nodes.insert(
                shelter,
                PathNode {
                    to_shelter: None,
                    distance: 0,
                    neighbours: Default::default(),
                },
            );
            let mut index = 0;

            while index < points.len() {
                let p = points[index];
                for dir in Direction::ALL {
                    let n = p + dir.to_unit_vector();
                    if paths.contains(&n) {
                        let distance = nodes.get(&p).unwrap().distance + 1;
                        nodes
                            .entry(n)
                            .or_insert_with(|| {
                                points.push(n);
                                PathNode {
                                    neighbours: Default::default(),
                                    distance,
                                    to_shelter: Some(dir.rev()),
                                }
                            })
                            .neighbours[dir.rev() as usize] = Some(index);
                    }
                }
                index += 1;
            }

            // Ignoring cases where there is more than one robot or shelter in the same area
            areas.push(Area {
                robot: robots
                    .iter()
                    .find_map(|r| points.iter().position(|p| p == r))?,
                path: points
                    .into_iter()
                    .map(|p| {
                        nodes
                            .get(&p)
                            .cloned()
                            .expect("all points have be processed")
                    })
                    .collect(),
            });
        }
        Some(Self(areas.into()))
    }

    fn number_of_shelter_instructions(&self) -> usize {
        self.0
            .iter()
            .flat_map(Area::robot_shelter_instructions)
            .count()
    }

    fn max_distance(&self, robots: &[usize]) -> usize {
        self.0
            .iter()
            .zip(robots)
            .map(|(a, r)| a.distance_to_shelter(*r))
            .max()
            .unwrap_or(usize::MAX)
    }

    fn step(&self, robots: &[usize], direction: Direction) -> Vec<usize> {
        self.0
            .iter()
            .zip(robots)
            .map(|(a, r)| a.try_move(*r, direction))
            .collect()
    }

    fn number_of_broadcast_instructions(&self) -> usize {
        let start: Vec<usize> = self.0.iter().map(Area::robot).collect();
        let mut best = HashMap::from([(start.clone(), 0)]);
        let mut open = BinaryHeap::from([Reverse((self.max_distance(&start), 0, start))]);

        while let Some(Reverse((_, g, state))) = open.pop() {
            if self.max_distance(&state) == 0 {
                return g;
            }
            if best[&state] < g {
                continue;
            }
            for dir in Direction::ALL {
                let next = self.step(&state, dir);
                if best.get(&next).is_none_or(|&b| g + 1 < b) {
                    best.insert(next.clone(), g + 1);
                    open.push(Reverse((g + 1 + self.max_distance(&next), g + 1, next)));
                }
            }
        }
        unreachable!()
    }
}

impl Map {
    fn product_of_numbers_of_shelter_instructions(&self) -> usize {
        self.0
            .iter()
            .map(Region::number_of_shelter_instructions)
            .product()
    }

    fn product_of_numbers_of_broadcast_shelter_instructions(&self) -> usize {
        self.0
            .iter()
            .map(Region::number_of_broadcast_instructions)
            .product()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGION_1: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

    const REGION_2: &str = "\
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

    const REGION_3: &str = "\
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    const BROADCASTS: [(&str, &str); 3] = [
        (REGION_1, "RRRRDLLLLDDDDRRUURRDD"),
        (REGION_2, "DDRRRRDDLLDRDRRR"),
        (REGION_3, "RRRLDLLDDDDRRDDRRRRUULLLUURRRRDDDD"),
    ];

    fn example() -> String {
        format!("{REGION_1}\n\n{REGION_2}\n\n{REGION_3}")
    }

    fn single_region(input: &str) -> Region {
        let mut regions = parse_map(input).0.into_vec();
        assert_eq!(regions.len(), 1, "expected a single region");
        regions.pop().unwrap()
    }

    fn directions(sequence: &str) -> Vec<Direction> {
        sequence
            .chars()
            .map(|c| match c {
                'U' => Direction::Up,
                'D' => Direction::Down,
                'L' => Direction::Left,
                'R' => Direction::Right,
                _ => panic!("invalid direction {c}"),
            })
            .collect()
    }

    const SHELTER: usize = 0;

    #[test]
    fn example_sequences_shelter_each_robot() {
        let region = single_region(REGION_1);
        let sequences = ["DDDDRRRR", "RRRRDDDD", "DDDDRRUURRDD"];
        for (area, sequence) in region.0.iter().zip(sequences) {
            let end = directions(sequence)
                .into_iter()
                .fold(area.robot, |index, direction| {
                    area.try_move(index, direction)
                });
            assert_eq!(end, SHELTER, "{sequence}");
        }
    }

    #[test]
    fn shelter_instructions_per_robot_region_1() {
        let region = single_region(REGION_1);
        let counts: Vec<_> = region
            .0
            .iter()
            .map(|area| area.robot_shelter_instructions().count())
            .collect();
        assert_eq!(counts, [8, 8, 12]);
    }

    #[test]
    fn shelter_instructions_region_1() {
        assert_eq!(single_region(REGION_1).number_of_shelter_instructions(), 28);
    }

    #[test]
    fn shelter_instructions_region_2() {
        assert_eq!(single_region(REGION_2).number_of_shelter_instructions(), 36);
    }

    #[test]
    fn shelter_instructions_region_3() {
        assert_eq!(single_region(REGION_3).number_of_shelter_instructions(), 48);
    }

    #[test]
    fn shelter_product_example() {
        assert_eq!(
            get_map_product_of_numbers_of_shelter_instructions(&example()),
            48384
        );
    }

    #[test]
    fn example_broadcasts_shelter_all_robots() {
        for (input, sequence) in BROADCASTS {
            let region = single_region(input);
            let mut robots: Vec<_> = region.0.iter().map(|area| area.robot).collect();
            for direction in directions(sequence) {
                for (robot, area) in robots.iter_mut().zip(&region.0) {
                    *robot = area.try_move(*robot, direction);
                }
            }
            assert!(robots.iter().all(|&robot| robot == SHELTER), "{sequence}");
        }
    }

    #[test]
    fn broadcast_instructions_region_1() {
        assert_eq!(
            single_region(REGION_1).number_of_broadcast_instructions(),
            21
        );
    }

    #[test]
    fn broadcast_instructions_region_2() {
        assert_eq!(
            single_region(REGION_2).number_of_broadcast_instructions(),
            16
        );
    }

    #[test]
    fn broadcast_instructions_region_3() {
        assert_eq!(
            single_region(REGION_3).number_of_broadcast_instructions(),
            34
        );
    }

    #[test]
    fn broadcast_product_example() {
        assert_eq!(
            get_map_product_of_numbers_of_broadcast_shelter_instructions(&example()),
            11424
        );
    }
}
