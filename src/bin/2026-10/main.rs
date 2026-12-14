mod area;
mod map;
mod region;

use aoc::Point;
use area::Area;
use map::Map;
use region::Region;

aoc::main!(
    product_of_shelter_instructions,
    product_of_broadcast_instructions
);

fn parse_map(input: &str) -> Map {
    let mut paths = vec![];
    let mut robots = vec![];
    let mut shelters = vec![];
    let mut regions = vec![];

    for (y, line) in input.lines().enumerate() {
        if line.is_empty() {
            regions.push(Region::new(&paths, &robots, &shelters).expect("invalid input"));
            paths = vec![];
            robots = vec![];
            shelters = vec![];
        }

        for (x, c) in line.chars().enumerate() {
            let point = Point::new(x.cast_signed(), y.cast_signed());
            match c {
                '.' => paths.push(point),
                '#' => {} // wall
                '@' => robots.push(point),
                'S' => shelters.push(point),
                _ => panic!("invalid char"),
            }
        }
    }

    regions.push(Region::new(&paths, &robots, &shelters).expect("invalid input"));
    Map(regions.into())
}

fn product_of_shelter_instructions(input: &str) -> usize {
    parse_map(input).product_of_numbers_of_shelter_instructions()
}

fn product_of_broadcast_instructions(input: &str) -> usize {
    parse_map(input).product_of_numbers_of_broadcast_shelter_instructions()
}

#[cfg(test)]
mod tests;
