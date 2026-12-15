pub trait StrExt {
    fn windows(&self, n: usize) -> impl Iterator<Item = &str>;
    fn char_windows<const N: usize>(&self) -> impl Iterator<Item = [char; N]>;
}

impl StrExt for str {
    fn windows(&self, n: usize) -> impl Iterator<Item = &str> {
        let starts = self.char_indices().map(|(i, _)| i);
        let ends = starts.clone().skip(n).chain(std::iter::once(self.len()));
        starts.zip(ends).map(|(s, e)| &self[s..e])
    }

    fn char_windows<const N: usize>(&self) -> impl Iterator<Item = [char; N]> {
        const { assert!(N > 0) };
        let mut window = [char::default(); N];
        let mut chars = self.chars();
        for (slot, c) in window[1..].iter_mut().zip(&mut chars) {
            *slot = c;
        }
        chars.map(move |c| {
            window.copy_within(1.., 0);
            window[N - 1] = c;
            window
        })
    }
}
