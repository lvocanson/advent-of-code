use crate::Area;
use aoc::{Direction, Point};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

pub struct Region(pub Box<[Area]>);

impl Region {
    pub fn new(paths: &[Point], robots: &[Point], shelters: &[Point]) -> Option<Self> {
        let paths: HashSet<Point> = paths
            .iter()
            .chain(robots)
            .chain(shelters)
            .copied()
            .collect();

        let areas = shelters
            .iter()
            .map(|&shelter| Area::new(shelter, &paths, robots))
            .collect::<Option<_>>()?;
        Some(Self(areas))
    }

    pub fn number_of_shelter_instructions(&self) -> usize {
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

    pub fn number_of_broadcast_instructions(&self) -> usize {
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
