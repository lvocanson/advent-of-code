use aoc::{Point, Vector};
use std::collections::HashMap;

fn main() {
    let input = aoc::input!();
    println!("Houses {}", number_of_houses(input));
    println!("Houses with bot {}", number_of_houses_with_bot(input));
}

fn number_of_houses(input: &str) -> usize {
    let mut map = HashMap::new();
    follow_iter(input.chars(), &mut map);
    map.len()
}

fn number_of_houses_with_bot(input: &str) -> usize {
    let santa_iter = input.chars().step_by(2);
    let bot_iter = input.chars().skip(1).step_by(2);
    let mut map = HashMap::new();
    follow_iter(santa_iter, &mut map);
    follow_iter(bot_iter, &mut map);
    map.len()
}

fn follow_iter(chars: impl Iterator<Item = char>, map: &mut HashMap<Point, usize>) {
    let mut loc = Point::ORIGIN;
    *map.entry(loc).or_insert(0) += 1;

    chars.for_each(|c| {
        match c {
            '^' => loc += Vector::UP,
            '>' => loc += Vector::RIGHT,
            'v' => loc += Vector::DOWN,
            '<' => loc += Vector::LEFT,
            _ => {}
        }
        *map.entry(loc).or_insert(0) += 1;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_of_houses_east() {
        assert_eq!(number_of_houses(">"), 2);
    }

    #[test]
    fn number_of_houses_square() {
        assert_eq!(number_of_houses("^>v<"), 4);
    }

    #[test]
    fn number_of_houses_back_and_forth() {
        assert_eq!(number_of_houses("^v^v^v^v^v"), 2);
    }

    #[test]
    fn number_of_houses_with_bot_north_south() {
        assert_eq!(number_of_houses_with_bot("^v"), 3);
    }

    #[test]
    fn number_of_houses_with_bot_square() {
        assert_eq!(number_of_houses_with_bot("^>v<"), 3);
    }

    #[test]
    fn number_of_houses_with_bot_back_and_forth() {
        assert_eq!(number_of_houses_with_bot("^v^v^v^v^v"), 11);
    }
}
