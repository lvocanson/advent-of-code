use crate::Door;
use aoc::Direction;
use std::collections::HashMap;

pub struct TravelCosts(HashMap<(Door, Door), usize>);

impl TravelCosts {
    pub fn new() -> Self {
        Self(HashMap::default())
    }

    pub fn set(&mut self, from: Door, to: Door, cost: usize) {
        self.0
            .entry((from, to))
            .and_modify(|c| *c = (*c).min(cost))
            .or_insert(cost);
    }

    pub fn iter(&self) -> impl Iterator<Item = (Door, Door, usize)> {
        self.0.iter().map(|(&(f, t), &c)| (f, t, c))
    }

    pub fn get_shortest(&self, from: Direction, to: Direction) -> Option<usize> {
        self.0
            .iter()
            .filter_map(|((f, t), cost)| {
                (f.direction() == from && t.direction() == to).then_some(cost)
            })
            .min()
            .copied()
    }
}
