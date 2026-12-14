use std::num::NonZeroUsize;

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub struct Light(NonZeroUsize);

impl Light {
    pub fn new(l: NonZeroUsize) -> Self {
        Self(l)
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(Self(s.parse().ok()?))
    }

    pub fn id(self) -> usize {
        self.0.get()
    }
}
