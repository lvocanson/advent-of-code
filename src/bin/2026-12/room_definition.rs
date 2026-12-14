use crate::{Door, RoomName, Tile, TravelCosts};
use aoc::{Direction, Point, SquareGrid};
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

type MundaneRoom = SquareGrid<Tile>;
type RecursiveRoom = SquareGrid<RoomName>;

#[derive(Clone, Debug)]
pub struct RoomDefinition {
    recursive: RecursiveRoom,
    mundane: MundaneRoom,
}

impl RoomDefinition {
    pub fn new(
        recursive: RecursiveRoom,
        mundane: MundaneRoom,
    ) -> Result<Self, (RecursiveRoom, MundaneRoom)> {
        if recursive.width() == mundane.width() {
            Ok(Self { recursive, mundane })
        } else {
            Err((recursive, mundane))
        }
    }

    pub fn size(&self) -> usize {
        self.recursive.width()
    }

    pub fn recursive(&self) -> &RecursiveRoom {
        &self.recursive
    }

    pub fn recursive_deployment_deps(&self) -> impl Iterator<Item = RoomName> + use<> {
        self.recursive()
            .iter()
            .copied()
            .collect::<HashSet<_>>()
            .into_iter()
    }

    fn mundane(&self) -> &MundaneRoom {
        &self.mundane
    }

    fn mundane_opening(&self, direction: Direction) -> Point {
        let last_idx = self.size().cast_signed() - 1;
        let middle = (self.size() / 2).cast_signed();
        let point = match direction {
            Direction::Up => Point::new(middle, 0),
            Direction::Down => Point::new(middle, last_idx),
            Direction::Left => Point::new(0, middle),
            Direction::Right => Point::new(last_idx, middle),
        };
        assert!(self.mundane()[point].is_walkable());
        assert!(self.mundane().neighbour(point, direction).is_none());
        point
    }

    pub fn mundane_travel_cost(&self) -> TravelCosts {
        let mut travel_cost = TravelCosts::new();
        for from in Direction::ALL {
            let beg = self.mundane_opening(from);

            let mut costs = HashMap::with_capacity(self.size());
            let mut bfs = VecDeque::with_capacity(Direction::ALL.len());
            costs.insert(beg, 0);
            bfs.push_back(beg);

            while let Some(p) = bfs.pop_front() {
                let cost = costs[&p] + 1;
                for direction in Direction::ALL {
                    if let Some(n) = self.mundane().neighbour(p, direction)
                        && self.mundane()[n].is_walkable()
                        && let Entry::Vacant(e) = costs.entry(n)
                    {
                        bfs.push_back(n);
                        e.insert(cost);
                    }
                }
            }

            for to in from.others() {
                let end = self.mundane_opening(to);
                if let Some(&c) = costs.get(&end) {
                    travel_cost.set(Door::new(from, 0), Door::new(to, 0), c);
                }
            }
        }

        travel_cost
    }
}
