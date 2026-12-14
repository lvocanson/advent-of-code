use aoc::{Direction, DirectionMap, Point};
use std::collections::{HashMap, HashSet};

struct PathNode {
    neighbours: DirectionMap<Option<usize>>,
    distance: usize,
    to_shelter: Option<Direction>,
}

impl PathNode {
    fn shelter() -> Self {
        Self {
            neighbours: DirectionMap::default(),
            distance: 0,
            to_shelter: None,
        }
    }

    fn towards_shelter(direction: Direction, distance: usize) -> Self {
        Self {
            neighbours: DirectionMap::default(),
            distance,
            to_shelter: Some(direction),
        }
    }
}

pub struct Area {
    path: Box<[PathNode]>,
    robot: usize,
}

impl Area {
    pub fn new(shelter: Point, paths: &HashSet<Point>, robots: &[Point]) -> Option<Self> {
        let mut points = vec![shelter];
        let mut nodes = HashMap::from([(shelter, PathNode::shelter())]);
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
                            PathNode::towards_shelter(dir.rev(), distance)
                        })
                        .neighbours[dir.rev()] = Some(index);
                }
            }
            index += 1;
        }

        // Ignoring cases where there is more than one robot or shelter in the same area
        let robot = robots
            .iter()
            .find_map(|r| points.iter().position(|p| p == r))?;
        let path = points
            .into_iter()
            .map(|p| nodes.remove(&p).expect("all points have be processed"))
            .collect();
        Some(Self { path, robot })
    }

    pub fn robot(&self) -> usize {
        self.robot
    }

    pub fn try_move(&self, index: usize, direction: Direction) -> usize {
        self.neighbour(index, direction).unwrap_or(index)
    }

    fn neighbour(&self, index: usize, direction: Direction) -> Option<usize> {
        self.path[index].neighbours[direction]
    }

    pub fn distance_to_shelter(&self, index: usize) -> usize {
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

    pub fn robot_shelter_instructions(&self) -> impl Iterator<Item = Direction> {
        self.shelter_instructions(self.robot)
    }
}
