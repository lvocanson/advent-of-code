use crate::Range;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Condition {
    Unconditional,
    LessThan(isize),
    GreaterThan(isize),
}

fn intersect(a: &Range, b: &Range) -> Option<Range> {
    let start = *a.start().max(b.start());
    let end = *a.end().min(b.end());
    (start <= end).then_some(start..=end)
}

impl Condition {
    pub fn check(self, value: isize) -> bool {
        match self {
            Self::Unconditional => true,
            Self::LessThan(i) => value < i,
            Self::GreaterThan(i) => value > i,
        }
    }

    pub fn split(self, range: Range) -> (Option<Range>, Option<Range>) {
        match self {
            Self::LessThan(t) => (
                t.checked_sub(1)
                    .and_then(|u| intersect(&range, &(isize::MIN..=u))),
                intersect(&range, &(t..=isize::MAX)),
            ),
            Self::GreaterThan(t) => (
                t.checked_add(1)
                    .and_then(|u| intersect(&range, &(u..=isize::MAX))),
                intersect(&range, &(isize::MIN..=t)),
            ),
            Self::Unconditional => (Some(range), None),
        }
    }
}
