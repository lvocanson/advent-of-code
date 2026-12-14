use crate::{Connection, Tile, Trace};
use aoc::{Direction, DirectionMap};

#[derive(Debug, Eq, PartialEq)]
pub struct Board {
    tiles: Vec<Tile>,
    width: usize,
}

impl Board {
    pub fn new(tiles: Vec<Tile>, width: usize) -> Option<Self> {
        (width > 0 && tiles.len().is_multiple_of(width)).then_some(Self { tiles, width })
    }

    fn height(&self) -> usize {
        self.tiles.len() / self.width
    }

    pub fn print_time(&self) -> usize {
        self.tiles
            .iter()
            .enumerate()
            .map(|(i, tile)| {
                if let Tile::Trace(trace) = tile {
                    self.position_factor(i) * trace.base_print_time()
                } else {
                    0
                }
            })
            .sum()
    }

    fn position_factor(&self, index: usize) -> usize {
        let distance_to_left = index % self.width;
        let distance_to_top = index / self.width;
        distance_to_left * 1000 + distance_to_top + 1
    }

    fn get_neighbour_index(&self, index: usize, direction: Direction) -> Option<usize> {
        let x = index % self.width;
        let y = index / self.width;
        match direction {
            Direction::Up => (y > 0).then(|| index - self.width),
            Direction::Down => (y + 1 < self.height()).then(|| index + self.width),
            Direction::Left => (x > 0).then(|| index - 1),
            Direction::Right => (x + 1 < self.width).then(|| index + 1),
        }
    }

    fn connection(&self, index: usize, direction: Direction) -> Connection {
        if let Tile::Damaged(clue) = self.tiles[index] {
            let clue = clue[direction];
            if clue != Connection::Possible {
                return clue;
            }
        }

        let Some(neighbour) = self.get_neighbour_index(index, direction) else {
            return Connection::Impossible;
        };
        match self.tiles[neighbour] {
            Tile::Damaged(clue) => clue[direction.rev()],
            Tile::Trace(trace) if trace.directions().contains(&direction.rev()) => {
                Connection::Mandatory
            }
            Tile::Trace(_) | Tile::Obstruction => Connection::Impossible,
        }
    }

    fn deduce_trace(&self, index: usize) -> Option<Trace> {
        use Connection::{Impossible, Mandatory, Possible};
        let mut connections = Direction::ALL.map(|d| (self.connection(index, d), d));
        connections.sort_unstable_by_key(|&(c, _)| c);
        let (first, second) = match connections {
            [(Mandatory, a), (Mandatory, b), (third, _), _] => {
                debug_assert!(third != Mandatory, "3 mandatory connections");
                (a, b)
            }
            [(_, a), (Possible, b), (Impossible, _), _] => (a, b),
            _ => return None,
        };
        Trace::from_directions(first, second)
    }

    fn partial_repair_step(&mut self) -> bool {
        let mut repaired_something = false;
        for index in 0..self.tiles.len() {
            if !matches!(self.tiles[index], Tile::Damaged(_)) {
                continue;
            }
            if let Some(trace) = self.deduce_trace(index) {
                self.tiles[index] = Tile::Trace(trace);
                repaired_something = true;
            }
        }
        repaired_something
    }

    pub fn partial_repair(&mut self) {
        while self.partial_repair_step() {}
    }

    fn follow_mandatory(&self, start: usize, mut direction: Direction) -> usize {
        let mut index = start;
        while let Some(d) = self.mandatory_except_direction(index, direction.rev()) {
            direction = d;
            index = self
                .get_neighbour_index(index, direction)
                .expect("trace leads outside the board");

            if index == start {
                break;
            }
        }
        index
    }

    fn mandatory_except_direction(&self, index: usize, direction: Direction) -> Option<Direction> {
        direction
            .others()
            .iter()
            .find(|&&d| self.connection(index, d) == Connection::Mandatory)
            .copied()
    }

    fn find_clue(&self, index: usize) -> DirectionMap<Connection> {
        let Tile::Damaged(mut clue) = self.tiles[index] else {
            return DirectionMap::splat(Connection::Possible);
        };

        for &direction in &Direction::ALL {
            clue[direction] = self.connection(index, direction);
            if clue[direction] == Connection::Possible
                && let Some(i) = self.get_neighbour_index(index, direction)
                && index == self.follow_mandatory(i, direction)
            {
                // Close the circuit too early
                clue[direction] = Connection::Impossible;
            }
        }

        clue
    }

    fn full_repair_step(&mut self) -> bool {
        let mut found_clue = false;
        for index in 0..self.tiles.len() {
            if let Tile::Damaged(clue) = self.tiles[index] {
                let new_clue = self.find_clue(index);
                if clue != new_clue {
                    self.tiles[index] = Tile::Damaged(new_clue);
                    found_clue = true;
                }
            }
        }
        found_clue
    }

    pub fn full_repair(&mut self) {
        self.partial_repair();
        while self.full_repair_step() {
            self.partial_repair();
        }
        assert!(
            !self.tiles.iter().any(|t| matches!(t, Tile::Damaged(_))),
            "stalled"
        );
    }
}
