use aoc::{Grid, Point, Rect};
use std::num::NonZeroUsize;

aoc::main!(lit_lights, total_brightness);

const SIZE: NonZeroUsize = NonZeroUsize::new(1000).unwrap();

fn lit_lights(input: &str) -> usize {
    let mut grid = Grid::from_elem(false, SIZE, SIZE);
    for Instruction { action, rect } in input.lines().map(parse_line) {
        let points = rect.points();
        match action {
            Action::TurnOn => points.for_each(|p| grid[p] = true),
            Action::Toggle => points.for_each(|p| grid[p] ^= true),
            Action::TurnOff => points.for_each(|p| grid[p] = false),
        }
    }
    grid.into_iter().filter(|b| *b).count()
}

fn total_brightness(input: &str) -> usize {
    let mut grid = Grid::from_elem(0usize, SIZE, SIZE);
    for Instruction { action, rect } in input.lines().map(parse_line) {
        let points = rect.points();
        match action {
            Action::TurnOn => points.for_each(|p| grid[p] += 1),
            Action::Toggle => points.for_each(|p| grid[p] += 2),
            Action::TurnOff => points.for_each(|p| grid[p] = grid[p].saturating_sub(1)),
        }
    }

    grid.into_iter().sum()
}

fn parse_line(line: &str) -> Instruction {
    let (action, points) = if let Some(points) = line.strip_prefix("turn on") {
        (Action::TurnOn, points)
    } else if let Some(points) = line.strip_prefix("toggle") {
        (Action::Toggle, points)
    } else if let Some(points) = line.strip_prefix("turn off") {
        (Action::TurnOff, points)
    } else {
        panic!("unknown action");
    };
    let (from, to) = points.split_once("through").expect("invalid composition");
    Instruction {
        action,
        rect: Rect::bounding([parse_point(from), parse_point(to)]),
    }
}

fn parse_point(point: &str) -> Point {
    let (x, y) = point.trim().split_once(',').expect("input is not a point");
    Point::new(
        x.parse().expect("fail to parse x component"),
        y.parse().expect("fail to parse y component"),
    )
}

struct Instruction {
    action: Action,
    rect: Rect,
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum Action {
    TurnOn,
    Toggle,
    TurnOff,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_lights_examples() {
        assert_eq!(lit_lights("turn on 0,0 through 999,999"), 1_000_000);
        assert_eq!(lit_lights("toggle 0,0 through 999,0"), 1000);
        assert_eq!(
            lit_lights("turn on 0,0 through 999,999\nturn off 499,499 through 500,500"),
            999_996
        );
    }

    #[test]
    fn total_brightness_examples() {
        assert_eq!(total_brightness("turn on 0,0 through 0,0"), 1);
        assert_eq!(total_brightness("toggle 0,0 through 999,999"), 2_000_000);
    }
}
