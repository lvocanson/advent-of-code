use super::*;
use aoc::Direction;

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
            .fold(area.robot(), |index, direction| {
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
    assert_eq!(product_of_shelter_instructions(&example()), 48384);
}

#[test]
fn example_broadcasts_shelter_all_robots() {
    for (input, sequence) in BROADCASTS {
        let region = single_region(input);
        let mut robots: Vec<_> = region.0.iter().map(Area::robot).collect();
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
    assert_eq!(product_of_broadcast_instructions(&example()), 11424);
}
