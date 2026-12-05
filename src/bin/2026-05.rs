use std::collections::HashSet;
use std::num::NonZeroU8;

fn main() {
    let input = aoc::input!();
    println!(
        "3 presses sum: {}",
        sum_combinations_of_at_most_three_presses(input)
    );
    println!(
        "any presses sum: {}",
        sum_combinations_of_any_number_of_presses(input)
    );
}

fn sum_combinations_of_at_most_three_presses(input: &str) -> usize {
    let buttons = parse_buttons(input);
    let mut numbers = HashSet::new();
    let display = 0;
    numbers.insert(display);

    for button in buttons.iter() {
        let display = button.press(display);
        numbers.insert(display);

        for button in buttons.iter() {
            let display = button.press(display);
            numbers.insert(display);

            for button in buttons.iter() {
                let display = button.press(display);
                numbers.insert(display);
            }
        }
    }

    numbers.into_iter().sum()
}

fn sum_combinations_of_any_number_of_presses(input: &str) -> usize {
    let buttons = parse_buttons(input);
    const MAX_DISPLAY: usize = 9999;
    let mut numbers = [false; MAX_DISPLAY + 1];
    let mut dfs_nums = vec![0];
    let mut sum = 0;

    while let Some(n) = dfs_nums.pop() {
        for button in buttons.iter() {
            let result = button.press(n);
            if result <= MAX_DISPLAY && !numbers[result] {
                numbers[result] = true;
                sum += result;
                dfs_nums.push(result);
            }
        }
    }
    sum
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|s| Button::new(s).expect("Invalid button"))
        .collect()
}

#[derive(Copy, Clone)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(NonZeroU8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn new(s: &str) -> Option<Self> {
        let s = s.strip_prefix('[')?.strip_suffix(']')?;
        match s {
            "oct" => return Some(Button::Octal),
            "bksp" => return Some(Button::Backspace),
            _ => {}
        }
        if let Some(n) = s.strip_prefix('*') {
            return Some(Button::Multiply(n.parse().ok()?));
        }
        if let Some(n) = s.strip_prefix('/') {
            return Some(Button::Divide(n.parse().ok()?));
        }
        if let Some((from, to)) = s.split_once("->") {
            return Some(Button::Replace(
                Self::parse_single_digit(from)?,
                Self::parse_single_digit(to)?,
            ));
        }
        Self::parse_single_digit(s).map(Button::Append)
    }

    fn parse_single_digit(s: &str) -> Option<u8> {
        let n = s.parse().ok()?;
        if n < 10 { Some(n) } else { None }
    }

    fn press(self, display: usize) -> usize {
        match self {
            Button::Append(i) => display * 10 + i as usize,
            Button::Multiply(i) => display * i as usize,
            Button::Divide(i) => display / i.get() as usize,
            Button::Replace(from, to) => display
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .expect("cannot fail, only using numbers in string"),
            Button::Octal => {
                if display == 0 {
                    return 0;
                }
                let mut octal = String::new();
                let mut num = display;
                while num > 0 {
                    let rem = num % 8;
                    octal.push_str(&rem.to_string());
                    num /= 8;
                }
                octal
                    .chars()
                    .rev()
                    .collect::<String>()
                    .parse()
                    .expect("cannot fail, only using numbers in string")
            }
            Button::Backspace => display / 10,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press_all(buttons: &str) -> usize {
        buttons
            .split_whitespace()
            .map(|s| Button::new(s).expect("invalid button"))
            .fold(0, |acc, b| b.press(acc))
    }

    macro_rules! press_tests {
        ($($name:ident: $buttons:literal => $expected:literal,)*) => {
            $(
                #[test]
                fn $name() {
                    assert_eq!(press_all($buttons), $expected);
                }
            )*
        };
    }

    press_tests! {
        display_0: "" => 0,
        display_1: "[9] [oct] [bksp]" => 1,
        display_2: "[9] [/2] [/2]" => 2,
        display_4: "[9] [/2]" => 4,
        display_5: "[9] [oct] [/2]" => 5,
        display_8: "[9] [*9] [bksp]" => 8,
        display_9: "[9]" => 9,
        display_11: "[9] [oct]" => 11,
        display_13: "[9] [oct] [oct]" => 13,
        display_36: "[9] [/2] [*9]" => 36,
        display_40: "[9] [*9] [/2]" => 40,
        display_49: "[9] [9] [/2]" => 49,
        display_81: "[9] [*9]" => 81,
        display_89: "[9] [*9] [1->9]" => 89,
        display_99: "[9] [9]" => 99,
        display_119: "[9] [oct] [9]" => 119,
        display_121: "[9] [*9] [oct]" => 121,
        display_143: "[9] [9] [oct]" => 143,
        display_729: "[9] [*9] [*9]" => 729,
        display_819: "[9] [*9] [9]" => 819,
        display_891: "[9] [9] [*9]" => 891,
        display_999: "[9] [9] [9]" => 999,
    }

    #[test]
    fn sum_of_3_example() {
        assert_eq!(
            sum_combinations_of_at_most_three_presses("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            4268
        );
    }
    #[test]
    fn sum_of_any_example() {
        assert_eq!(
            sum_combinations_of_any_number_of_presses("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            35332647
        );
    }
}
