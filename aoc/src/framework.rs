/// Expands to the puzzle input of the binary being compiled, as a
/// `&'static str` embedded at compile time.
///
/// The input is `inputs/<binary name>.txt` next to the `Cargo.toml` of the
/// calling crate. The build script downloads it when it is missing.
#[macro_export]
macro_rules! input {
    () => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/inputs/",
            env!("CARGO_BIN_NAME"),
            ".txt"
        ))
    };
}

#[macro_export]
macro_rules! main {
    ($($func:path),+ $(,)?) => {
        fn main() {
            let input: &'static str = $crate::input!();
            $($crate::framework::run(stringify!($func), $func, input);)+
        }
    };
}

pub fn run<T: PuzzleAnswer>(name: &str, func: impl FnOnce(&str) -> T, input: &str) {
    let start = std::time::Instant::now();
    let answer = func(input);
    let elapsed = start.elapsed();
    let answer = std::fmt::from_fn(|f| PuzzleAnswer::fmt(&answer, f));
    println!("{name} ({elapsed:.2?}): {answer}");
}

pub trait PuzzleAnswer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result;
}

macro_rules! answer_via_display {
    ($($t:ty),+ $(,)?) => {$(
        impl PuzzleAnswer for $t {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Display::fmt(self, f)
            }
        }
    )+};
}

answer_via_display!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, char, str, String,
);

impl<T: PuzzleAnswer + ?Sized> PuzzleAnswer for &T {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        PuzzleAnswer::fmt(*self, f)
    }
}
