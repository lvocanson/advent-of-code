mod board;
mod trace;

use aoc::DirectionMap;
use board::Board;
use trace::Trace;

aoc::main!(partial_repair_time, full_repair_time);

fn parse_tile(tile: char) -> Tile {
    match tile {
        '#' => Tile::Obstruction,
        '.' => Tile::Damaged(DirectionMap::splat(Connection::Possible)),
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
    Board::new(tiles, width).expect("invalid board parsing")
}

fn partial_repair_time(input: &str) -> usize {
    let mut board = parse_board(input);
    board.partial_repair();
    board.print_time()
}

fn full_repair_time(input: &str) -> usize {
    let mut board = parse_board(input);
    board.full_repair();
    board.print_time()
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Tile {
    Obstruction,
    Damaged(DirectionMap<Connection>),
    Trace(Trace),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Connection {
    Mandatory,
    Possible,
    Impossible,
}

#[cfg(test)]
mod tests;
