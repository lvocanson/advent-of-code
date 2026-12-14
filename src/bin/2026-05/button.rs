use std::num::NonZeroU8;

#[derive(Copy, Clone)]
pub enum Button {
    Append(u8),
    Multiply(u8),
    Divide(NonZeroU8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    pub fn new(s: &str) -> Option<Self> {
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

    pub fn press(self, display: usize) -> usize {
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
