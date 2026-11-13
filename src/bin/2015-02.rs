use std::num::ParseIntError;
use std::str::FromStr;
use thiserror::Error;

fn main() {
    let input = aoc::input!();
    let boxes = parse(input);
    let (wrap, ribbon) = boxes.fold((0, 0), |(acc_wrap, acc_ribbon), b| {
        (acc_wrap + b.wrap_area(), acc_ribbon + b.ribbon_length())
    });
    println!("Total wrap: {wrap}");
    println!("Total ribbon: {ribbon}");
}

fn parse(input: &str) -> impl Iterator<Item = Box> {
    input.split_whitespace().map(|s| s.parse()).flatten()
}

struct Box {
    l: usize,
    w: usize,
    h: usize,
}

impl Box {
    fn smallest_side(&self) -> (usize, usize) {
        if self.l < self.w {
            if self.w < self.h {
                (self.l, self.w)
            } else {
                (self.l, self.h)
            }
        } else {
            if self.l < self.h {
                (self.w, self.l)
            } else {
                (self.w, self.h)
            }
        }
    }

    fn area(&self) -> usize {
        2 * self.l * self.w + 2 * self.w * self.h + 2 * self.h * self.l
    }

    fn area_of_smallest_side(&self) -> usize {
        let (a, b) = self.smallest_side();
        a * b
    }

    fn wrap_area(&self) -> usize {
        self.area() + self.area_of_smallest_side()
    }

    fn smallest_perimeter(&self) -> usize {
        let (a, b) = self.smallest_side();
        2 * a + 2 * b
    }

    fn volume(&self) -> usize {
        self.l * self.w * self.h
    }

    fn ribbon_length(&self) -> usize {
        self.smallest_perimeter() + self.volume()
    }
}

#[derive(Debug, Error)]
enum BoxParsingError {
    #[error("missing field")]
    MissingField,
    #[error("invalid number: {0}")]
    ParseInt(#[from] ParseIntError),
    #[error("too many fields")]
    TooManyFields,
}

impl FromStr for Box {
    type Err = BoxParsingError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut num = s.split('x').map(str::parse::<usize>);
        let l = num.next().ok_or(BoxParsingError::MissingField)??;
        let w = num.next().ok_or(BoxParsingError::MissingField)??;
        let h = num.next().ok_or(BoxParsingError::MissingField)??;
        if num.next().is_some() {
            Err(BoxParsingError::TooManyFields)
        } else {
            Ok(Self { l, w, h })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_area_2x3x4() {
        let present = Box { l: 2, w: 3, h: 4 };
        assert_eq!(present.area(), 52);
        assert_eq!(present.area_of_smallest_side(), 6);
        assert_eq!(present.wrap_area(), 58);
    }

    #[test]
    fn wrap_area_1x1x10() {
        let present = Box { l: 1, w: 1, h: 10 };
        assert_eq!(present.area(), 42);
        assert_eq!(present.area_of_smallest_side(), 1);
        assert_eq!(present.wrap_area(), 43);
    }

    #[test]
    fn ribbon_length_2x3x4() {
        let present = Box { l: 2, w: 3, h: 4 };
        assert_eq!(present.smallest_perimeter(), 10);
        assert_eq!(present.volume(), 24);
        assert_eq!(present.ribbon_length(), 34);
    }

    #[test]
    fn ribbon_length_1x1x10() {
        let present = Box { l: 1, w: 1, h: 10 };
        assert_eq!(present.smallest_perimeter(), 4);
        assert_eq!(present.volume(), 10);
        assert_eq!(present.ribbon_length(), 14);
    }
}
