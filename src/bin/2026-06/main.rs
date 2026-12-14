mod instruction_manual;
mod light;

use aoc::Point;
use instruction_manual::InstructionManual;
use light::Light;
use std::num::NonZeroUsize;

aoc::main!(id_middle_of_the_grid, coordinates_of_2026);

fn coordinates_of_2026(input: &str) -> Point {
    get_coordinates_of_id(
        input,
        [Point::new(47, 30), Point::new(29, 59), Point::new(56, 35)],
        2026,
    )
}

fn id_middle_of_the_grid(input: &str) -> usize {
    parse_manual(input)
        .expect("invalid input")
        .get_center()
        .id()
}

fn get_coordinates_of_id(input: &str, anchors: [Point; 3], id: usize) -> Point {
    parse_manual(input)
        .expect("invalid input")
        .get_light_coordinates_from_anchors(
            Light::new(NonZeroUsize::new(id).expect("invalid id")),
            anchors,
        )
}

fn parse_manual(input: &str) -> Option<InstructionManual> {
    let mut manual = InstructionManual::default();
    for mut it in input.lines().map(|s| s.split(['-', ','])) {
        let id = Light::parse(it.next()?)?;
        for conn in it {
            manual.add_double_connection(id, Light::parse(conn)?);
        }
    }
    Some(manual)
}

#[cfg(test)]
mod tests;
