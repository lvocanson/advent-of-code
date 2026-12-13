use std::num::NonZeroUsize;

fn main() {
    let input = aoc::input!();
    println!("Password: {}", find_password(input));
    println!("Actual: {}", find_actual_password(input));
}

fn find_password(input: &str) -> String {
    let (seed, start, length) = parse_input(input).expect("invalid input");
    Seed::new(seed)
        .expect("invalid seed")
        .get_password(start, length)
}

fn find_actual_password(input: &str) -> String {
    const PASSWORD_START_ADDITION: usize = 100_000_000_000_000;
    let (seed, start, length) = parse_input(input).expect("invalid input");
    let start = start
        .checked_add(PASSWORD_START_ADDITION)
        .expect("addition too large");
    Seed::new(seed)
        .expect("invalid seed")
        .get_password(start, length)
}

fn parse_input(input: &str) -> Option<(&str, NonZeroUsize, usize)> {
    let mut lines = input.lines();
    let mut field = |prefix| lines.next()?.strip_prefix(prefix);
    let seed = field("Seed: ")?;
    let start = field("Password start: ")?.parse().ok()?;
    let length = field("Password length: ")?.parse().ok()?;
    Some((seed, start, length))
}

struct Seed<'a>(&'a [u8]);

impl<'a> Seed<'a> {
    fn new(seed: &'a str) -> Option<Self> {
        seed.is_ascii().then_some(Self(seed.as_bytes()))
    }

    fn get_char_at_index(&self, mut index: usize) -> char {
        let len = self.0.len();
        assert!(len >= 2, "infinite loop ahead");

        while index >= len {
            let i = index - len;
            // step * (step + 1) / 2 <= i < (step + 1) * (step + 2) / 2
            // <=>
            let step = ((8 * i + 1).isqrt() - 1) / 2;
            let write_end = (step + 1) * (step + 2) / 2;
            index = step + write_end - i - 1;
        }
        self.0[index].into()
    }

    fn get_password(&self, start: NonZeroUsize, length: usize) -> String {
        let start = start.get() - 1;
        (0..length)
            .map(|i| self.get_char_at_index(start + i))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_example() {
        let input = "\
Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(find_password(input), "dceacbed");
    }

    #[test]
    fn actual_password_example() {
        let input = "\
Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(find_actual_password(input), "edebcaac");
    }
}
