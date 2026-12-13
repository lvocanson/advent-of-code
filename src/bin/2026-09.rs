use aoc::Direction;

fn main() {
    let input = aoc::input!();
    println!("Partial: {}", get_partial_repair_time(input));
    println!("Full: {}", get_full_repair_time(input));
}

fn parse_tile(tile: char) -> Tile {
    match tile {
        '#' => Tile::Obstruction,
        '.' => Tile::Damaged(RepairClue::none()),
        '|' => Tile::Trace(Trace::Vertical),
        '-' => Tile::Trace(Trace::Horizontal),
        'F' => Tile::Trace(Trace::BelowRight),
        '7' => Tile::Trace(Trace::BelowLeft),
        'L' => Tile::Trace(Trace::AboveRight),
        'J' => Tile::Trace(Trace::AboveLeft),
        _ => panic!("invalid tile char"),
    }
}

fn parse_board(input: &str) -> Board {
    let mut tiles = vec![];
    let mut width = 0;
    for line in input.lines() {
        if width == 0 {
            width = line.len();
        } else {
            assert_eq!(width, line.len(), "input is not a rectangular board");
        }
        tiles.extend(line.chars().map(parse_tile));
    }
    Board { tiles, width }
}

fn get_partial_repair_time(input: &str) -> usize {
    let mut board = parse_board(input);
    board.partial_repair();
    board.print_time()
}

fn get_full_repair_time(input: &str) -> usize {
    let mut board = parse_board(input);
    board.full_repair();
    board.print_time()
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
struct RepairClue([Connection; Direction::ALL.len()]);

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Trace {
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Tile {
    Obstruction,
    Damaged(RepairClue),
    Trace(Trace),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Connection {
    Mandatory,
    Possible,
    Impossible,
}

struct Board {
    tiles: Vec<Tile>,
    width: usize,
}

impl RepairClue {
    fn none() -> Self {
        Self([Connection::Possible; Direction::ALL.len()])
    }

    fn directional_clue(self, direction: Direction) -> Connection {
        self.0[direction as usize]
    }

    fn directional_clue_mut(&mut self, direction: Direction) -> &mut Connection {
        &mut self.0[direction as usize]
    }
}

impl Trace {
    fn base_print_time(self) -> usize {
        match self {
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::BelowRight => 5,
            Trace::BelowLeft => 7,
            Trace::AboveRight => 11,
            Trace::AboveLeft => 13,
        }
    }

    fn from_directions(first: Direction, second: Direction) -> Option<Self> {
        use Direction::{Down, Left, Right, Up};
        match (first, second) {
            (Up, Down) | (Down, Up) => Some(Trace::Vertical),
            (Left, Right) | (Right, Left) => Some(Trace::Horizontal),
            (Down, Right) | (Right, Down) => Some(Trace::BelowRight),
            (Down, Left) | (Left, Down) => Some(Trace::BelowLeft),
            (Up, Right) | (Right, Up) => Some(Trace::AboveRight),
            (Up, Left) | (Left, Up) => Some(Trace::AboveLeft),
            _ => None, // first == second
        }
    }

    fn directions(self) -> [Direction; 2] {
        match self {
            Trace::Vertical => [Direction::Up, Direction::Down],
            Trace::Horizontal => [Direction::Left, Direction::Right],
            Trace::BelowRight => [Direction::Down, Direction::Right],
            Trace::BelowLeft => [Direction::Down, Direction::Left],
            Trace::AboveRight => [Direction::Up, Direction::Right],
            Trace::AboveLeft => [Direction::Up, Direction::Left],
        }
    }
}

impl Board {
    fn height(&self) -> usize {
        self.tiles.len() / self.width
    }

    fn print_time(&self) -> usize {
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
            let clue = clue.directional_clue(direction);
            if clue != Connection::Possible {
                return clue;
            }
        }

        let Some(neighbour) = self.get_neighbour_index(index, direction) else {
            return Connection::Impossible;
        };
        match self.tiles[neighbour] {
            Tile::Damaged(clue) => clue.directional_clue(direction.rev()),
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

    fn partial_repair(&mut self) {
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

    fn find_clue(&self, index: usize) -> RepairClue {
        let Tile::Damaged(mut clue) = self.tiles[index] else {
            return RepairClue::none();
        };

        for &direction in &Direction::ALL {
            let clue = clue.directional_clue_mut(direction);
            *clue = self.connection(index, direction);
            if *clue == Connection::Possible
                && let Some(i) = self.get_neighbour_index(index, direction)
                && index == self.follow_mandatory(i, direction)
            {
                // Close the circuit too early
                *clue = Connection::Impossible;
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

    fn full_repair(&mut self) {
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

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL_DAMAGED: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

    const SMALL_REPAIRED: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    const TINY: &str = "\
F-7
|#|
L-J";

    const LARGE_DAMAGED: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    const LARGE_REPAIRED: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

    const SMALL_FULL_REPAIRED: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";

    const LARGE_FULL_REPAIRED: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

    fn assert_partial_repaired(damaged: &str, repaired: &str) {
        let mut board = parse_board(damaged);
        board.partial_repair();
        assert_eq!(board.tiles, parse_board(repaired).tiles);
    }

    fn assert_full_repaired(damaged: &str, repaired: &str) {
        let mut board = parse_board(damaged);
        board.full_repair();
        assert_eq!(board.tiles, parse_board(repaired).tiles);
    }

    #[test]
    fn print_time_tiny() {
        assert_eq!(parse_board(TINY).print_time(), 50104);
    }

    #[test]
    fn print_time_small_repaired() {
        assert_eq!(parse_board(SMALL_REPAIRED).print_time(), 290_521);
    }

    #[test]
    fn print_time_large_repaired() {
        assert_eq!(parse_board(LARGE_REPAIRED).print_time(), 1_853_455);
    }

    #[test]
    fn repair_small() {
        assert_partial_repaired(SMALL_DAMAGED, SMALL_REPAIRED);
    }

    #[test]
    fn repair_large() {
        assert_partial_repaired(LARGE_DAMAGED, LARGE_REPAIRED);
    }

    #[test]
    fn repair_time_tiny() {
        assert_eq!(get_partial_repair_time(TINY), 50104);
    }

    #[test]
    fn repair_time_small() {
        assert_eq!(get_partial_repair_time(SMALL_DAMAGED), 290_521);
    }

    #[test]
    fn repair_time_large() {
        assert_eq!(get_partial_repair_time(LARGE_DAMAGED), 1_853_455);
    }

    #[test]
    fn print_time_small_full_repaired() {
        assert_eq!(parse_board(SMALL_FULL_REPAIRED).print_time(), 662_985);
    }

    #[test]
    fn print_time_large_full_repaired() {
        assert_eq!(parse_board(LARGE_FULL_REPAIRED).print_time(), 2_663_193);
    }

    #[test]
    fn full_repair_small() {
        assert_full_repaired(SMALL_DAMAGED, SMALL_FULL_REPAIRED);
    }

    #[test]
    fn full_repair_large() {
        assert_full_repaired(LARGE_DAMAGED, LARGE_FULL_REPAIRED);
    }

    #[test]
    fn full_repair_from_partial_small() {
        assert_full_repaired(SMALL_REPAIRED, SMALL_FULL_REPAIRED);
    }

    #[test]
    fn full_repair_time_small() {
        assert_eq!(get_full_repair_time(SMALL_DAMAGED), 662_985);
    }

    #[test]
    fn full_repair_time_large() {
        assert_eq!(get_full_repair_time(LARGE_DAMAGED), 2_663_193);
    }
}
