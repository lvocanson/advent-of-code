use aoc::{Point, Vector};
use std::collections::HashMap;
use std::fmt::{Debug, Display, Formatter, Write};
use std::num::NonZeroUsize;
use std::ops::MulAssign;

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
            debug_assert_eq!(e1.rhs, Vector::ZERO, "contradiction detected");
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

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
struct Location(NonZeroUsize);

enum Instruction {
    At { point: Point },
    From { from: Location, offset: Vector },
    Between { a: Location, b: Location },
}

struct Equation {
    terms: HashMap<Location, isize>,
    rhs: Vector,
}

impl Location {
    fn parse(name: &str) -> Option<Self> {
        name.bytes()
            .try_fold(0usize, |acc, b| {
                if !b.is_ascii_uppercase() {
                    return None;
                }
                acc.checked_mul(26)?.checked_add((b - b'A' + 1).into())
            })
            .and_then(NonZeroUsize::new) // Reject empty names
            .map(Self)
    }
}

impl Equation {
    fn new(location: Location, instruction: &Instruction) -> Self {
        match *instruction {
            Instruction::At { point } => {
                let mut terms = HashMap::with_capacity(1);
                terms.insert(location, 1);
                Self {
                    terms,
                    rhs: point - Point::ORIGIN,
                }
            }
            Instruction::From { from, offset } => {
                let mut terms = HashMap::with_capacity(2);
                terms.insert(location, 1);
                terms.insert(from, -1);
                Self { terms, rhs: offset }
            }
            Instruction::Between { a, b } => {
                let mut terms = HashMap::with_capacity(3);
                terms.insert(location, 2);
                terms.insert(a, -1);
                terms.insert(b, -1);
                Self {
                    terms,
                    rhs: Vector::ZERO,
                }
            }
        }
    }

    fn smallest_term(&self) -> Option<(Location, isize)> {
        self.terms
            .iter()
            .min_by_key(|(_, c)| c.unsigned_abs())
            .map(|(&l, &c)| (l, c))
    }

    fn replace_location_with_equation(
        &mut self,
        location: Location,
        coefficient: isize,
        equation: &Equation,
    ) {
        let Some(&loc_coef) = self.terms.get(&location) else {
            return; // Nothing to replace
        };
        *self *= coefficient;

        for (loc, coef) in &equation.terms {
            let coef = coef * loc_coef;
            *self.terms.entry(*loc).or_insert(0) -= coef;
        }
        self.rhs = self.rhs - equation.rhs * loc_coef;
    }

    fn simplify(&mut self) {
        let gcd = |a: isize, b: isize| -> isize {
            let mut a = a.abs();
            let mut b = b.abs();
            while b != 0 {
                let m = a % b;
                a = b;
                b = m;
            }
            a
        };
        self.terms.retain(|_, c| *c != 0);
        let div = self
            .terms
            .values()
            .fold(gcd(self.rhs.dx, self.rhs.dy), |div, &coef| gcd(div, coef));
        if div > 0 {
            self.rhs = self.rhs / div;
            self.terms.values_mut().for_each(|c| *c /= div);
        }
    }

    fn solve(&self) -> Option<(Location, Point)> {
        let mut it = self.terms.iter();
        if let (Some((&location, &coef)), None) = (it.next(), it.next()) {
            Some((location, Point::ORIGIN + self.rhs / coef))
        } else {
            None
        }
    }
}

impl Display for Location {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        fn write_digits(n: usize, f: &mut Formatter<'_>) -> std::fmt::Result {
            if n == 0 {
                return Ok(());
            }
            let n = n - 1;
            write_digits(n / 26, f)?;

            #[expect(clippy::cast_possible_truncation, reason = "n % 26 < 26")]
            f.write_char(char::from(b'A' + (n % 26) as u8))
        }
        write_digits(self.0.get(), f)
    }
}

impl Debug for Location {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self, f)
    }
}

impl MulAssign<isize> for Equation {
    fn mul_assign(&mut self, rhs: isize) {
        for coef in self.terms.values_mut() {
            *coef *= rhs;
        }
        self.rhs = self.rhs * rhs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn location_descriptions() {
        let instructions = "\
X is at 123,456
Y is -2,+8 from X
Z is between X and Y";
        assert_eq!(
            find_location_in_instructions("Y", instructions),
            Point::new(121, 464)
        );
        assert_eq!(
            find_location_in_instructions("Z", instructions),
            Point::new(122, 460)
        );
    }

    #[test]
    fn shovel_example() {
        let instructions = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!(
            find_location_in_instructions("SHOVEL", instructions),
            Point::new(10185, 13797)
        );
    }
}
