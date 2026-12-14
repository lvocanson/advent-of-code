use crate::{Instruction, Location};
use aoc::{Point, Vector};
use std::collections::HashMap;
use std::ops::MulAssign;

pub struct Equation {
    terms: HashMap<Location, isize>,
    rhs: Vector,
}

impl Equation {
    pub fn new(location: Location, instruction: &Instruction) -> Self {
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

    pub fn smallest_term(&self) -> Option<(Location, isize)> {
        self.terms
            .iter()
            .min_by_key(|(_, c)| c.unsigned_abs())
            .map(|(&l, &c)| (l, c))
    }

    pub fn replace_location_with_equation(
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

    pub fn simplify(&mut self) {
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

        debug_assert!(
            !(self.terms.is_empty() && self.rhs != Vector::ZERO),
            "contradiction detected"
        );
    }

    pub fn solve(&self) -> Option<(Location, Point)> {
        let mut it = self.terms.iter();
        if let (Some((&location, &coef)), None) = (it.next(), it.next()) {
            Some((location, Point::ORIGIN + self.rhs / coef))
        } else {
            None
        }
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
