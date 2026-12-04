use std::ops::Deref;

fn main() {
    let input = aoc::input!();
    println!("Nb: {}", get_min_number_of_instructions(input));
    println!(
        "Nb ignoring whitespace: {}",
        get_min_number_of_instructions_ignoring_whitespace(input)
    );
}

fn get_min_number_of_instructions(input: &str) -> usize {
    input
        .split_whitespace()
        .map(|s| Barcode::new(s).get_min_instructions().len())
        .sum()
}

fn get_min_number_of_instructions_ignoring_whitespace(input: &str) -> usize {
    let input = input.split_whitespace().collect::<String>();
    Barcode::new(&input).get_min_instructions().len()
}

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Illegible,
}

#[derive(Clone)]
struct Barcode(Box<[Color]>);

impl Color {
    fn new(c: char) -> Self {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            '?' => Color::Illegible,
            _ => panic!("Invalid color"),
        }
    }

    fn is_legible(self) -> bool {
        self != Color::Illegible
    }
}

impl Barcode {
    fn new(str: &str) -> Self {
        Self(str.chars().map(|c| Color::new(c)).collect())
    }

    fn get_min_instructions(&self) -> Barcode {
        for m in 1..self.len() {
            let mut barcode = vec![];
            barcode.reserve(m);
            for i in 0..m {
                barcode.push(self.first_legible_color(i, m))
            }

            let barcode = Barcode(barcode.into_boxed_slice());
            if self.is_repetition_of(&barcode) {
                return barcode;
            }
        }

        self.clone()
    }

    fn is_repetition_of(&self, barcode: &Barcode) -> bool {
        self.iter()
            .enumerate()
            .find(|&(i, &c)| c.is_legible() && c != barcode[i % barcode.len()])
            .is_none()
    }

    fn first_legible_color(&self, start: usize, step: usize) -> Color {
        self.iter()
            .skip(start)
            .step_by(step)
            .find(|c| c.is_legible())
            .cloned()
            .unwrap_or(Color::Illegible)
    }
}

impl Deref for Barcode {
    type Target = [Color];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeating_pattern() {
        assert_eq!(get_min_number_of_instructions("rgbrgbrgbr"), 3);
    }

    #[test]
    fn leading_illegible() {
        assert_eq!(get_min_number_of_instructions("?rv"), 2);
    }

    #[test]
    fn illegible_between_legible() {
        assert_eq!(get_min_number_of_instructions("o??v???y"), 5);
    }

    #[test]
    fn illegible_around_legible() {
        assert_eq!(get_min_number_of_instructions("??bg?v??"), 4);
    }

    #[test]
    fn single_legible() {
        assert_eq!(get_min_number_of_instructions("??b?????"), 1);
    }

    #[test]
    fn only_illegible() {
        assert_eq!(get_min_number_of_instructions("???"), 1);
    }

    #[test]
    fn total_of_all_examples() {
        let input = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(get_min_number_of_instructions(input), 16);
    }

    #[test]
    fn giant_barcode_ignore_whitespace() {
        let input = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(
            get_min_number_of_instructions_ignoring_whitespace(input),
            16
        );
    }
}
