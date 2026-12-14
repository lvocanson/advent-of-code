mod equation;
mod location;

use aoc::{Point, Vector};
use equation::Equation;
use location::Location;
use std::collections::HashMap;

aoc::main!(shovel_location, x_location);

fn shovel_location(input: &str) -> Point {
    find_location_in_instructions("SHOVEL", input)
}

fn x_location(input: &str) -> Point {
    find_location_in_instructions("X", input)
}

fn parse_instructions(input: &str) -> Vec<Equation> {
    let mut equations = vec![];
    for line in input.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        match words.as_slice() {
            [name, "is", "at", coords] => equations.push(Equation::new(
                parse_location(name),
                &Instruction::At {
                    point: parse_point(coords),
                },
            )),
            [name, "is", offset, "from", from] => equations.push(Equation::new(
                parse_location(name),
                &Instruction::From {
                    from: parse_location(from),
                    offset: parse_vector(offset),
                },
            )),
            [name, "is", "between", a, "and", b] => equations.push(Equation::new(
                parse_location(name),
                &Instruction::Between {
                    a: parse_location(a),
                    b: parse_location(b),
                },
            )),
            _ => panic!("invalid instruction line"),
        }
    }
    equations
}

fn parse_location(name: &str) -> Location {
    Location::parse(name).expect("invalid name")
}

fn parse_point(point: &str) -> Point {
    let Some((Ok(x), Ok(y))) = point.split_once(',').map(|(x, y)| (x.parse(), y.parse())) else {
        panic!("invalid point")
    };
    Point::new(x, y)
}

fn parse_vector(vector: &str) -> Vector {
    parse_point(vector) - Point::ORIGIN
}

fn find_location_in_instructions(location: &str, input: &str) -> Point {
    let location = parse_location(location);
    let mut equations = parse_instructions(input);
    let mut pivots = HashMap::with_capacity(equations.len());

    while let Some(e1) = equations.pop() {
        let Some((loc, coef)) = e1.smallest_term() else {
            continue; // Empty equation
        };

        for e2 in equations.iter_mut().chain(pivots.values_mut()) {
            e2.replace_location_with_equation(loc, coef, &e1);
            e2.simplify();
        }

        let old_value = pivots.insert(loc, e1);
        debug_assert!(old_value.is_none(), "pivot overwritten");
    }

    let (loc, point) = pivots
        .get(&location)
        .expect("location is not in input")
        .solve()
        .expect("solution not found");
    debug_assert_eq!(loc, location, "pivots[location] should contain location");
    point
}

enum Instruction {
    At { point: Point },
    From { from: Location, offset: Vector },
    Between { a: Location, b: Location },
}

#[cfg(test)]
mod tests;
