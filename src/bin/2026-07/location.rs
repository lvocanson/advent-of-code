use std::fmt::{Debug, Display, Formatter, Write};
use std::num::NonZeroUsize;

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Location(NonZeroUsize);

impl Location {
    pub fn parse(name: &str) -> Option<Self> {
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
