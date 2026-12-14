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
    assert_eq!(board, parse_board(repaired));
}

fn assert_full_repaired(damaged: &str, repaired: &str) {
    let mut board = parse_board(damaged);
    board.full_repair();
    assert_eq!(board, parse_board(repaired));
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
    assert_eq!(partial_repair_time(TINY), 50104);
}

#[test]
fn repair_time_small() {
    assert_eq!(partial_repair_time(SMALL_DAMAGED), 290_521);
}

#[test]
fn repair_time_large() {
    assert_eq!(partial_repair_time(LARGE_DAMAGED), 1_853_455);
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
    assert_eq!(full_repair_time(SMALL_DAMAGED), 662_985);
}

#[test]
fn full_repair_time_large() {
    assert_eq!(full_repair_time(LARGE_DAMAGED), 2_663_193);
}
