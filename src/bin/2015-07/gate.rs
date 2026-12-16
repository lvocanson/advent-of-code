use std::num::NonZeroUsize;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum Gate {
    Signal(Component),
    And(Component, Component),
    Or(Component, Component),
    LeftShift(Component, u8),
    RightShift(Component, u8),
    Not(Component),
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum Component {
    Wire(WireId),
    Signal(Signal),
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct WireId(NonZeroUsize);

pub type Signal = u16;

impl Gate {
    pub fn from_str(str: &str) -> Option<Self> {
        if let Some(comp) = Component::from_str(str) {
            return Some(Self::Signal(comp));
        }

        if let Some((a, b)) = str.split_once(" AND ") {
            return Component::from_str(a)
                .zip(Component::from_str(b))
                .map(|(a, b)| Self::And(a, b));
        }

        if let Some((a, b)) = str.split_once(" OR ") {
            return Component::from_str(a)
                .zip(Component::from_str(b))
                .map(|(a, b)| Self::Or(a, b));
        }

        if let Some((a, b)) = str.split_once(" LSHIFT ") {
            return Component::from_str(a)
                .zip(b.parse().ok())
                .map(|(a, b)| Self::LeftShift(a, b));
        }

        if let Some((a, b)) = str.split_once(" RSHIFT ") {
            return Component::from_str(a)
                .zip(b.parse().ok())
                .map(|(a, b)| Self::RightShift(a, b));
        }

        if let Some(comp) = str.strip_prefix("NOT ") {
            return Component::from_str(comp).map(Self::Not);
        }

        None
    }

    pub fn wire_dependency(self) -> [Option<WireId>; 2] {
        match self {
            Gate::And(a, b) | Gate::Or(a, b) => [a.dependency(), b.dependency()],
            Gate::Signal(a) | Gate::LeftShift(a, _) | Gate::RightShift(a, _) | Gate::Not(a) => {
                [a.dependency(), None]
            }
        }
    }

    pub fn replace_dependency(&mut self, wire: WireId, signal: Signal) {
        match self {
            Gate::And(a, b) | Gate::Or(a, b) => {
                if a == &Component::Wire(wire) {
                    *a = Component::Signal(signal);
                }
                if b == &Component::Wire(wire) {
                    *b = Component::Signal(signal);
                }
            }
            Gate::Signal(a) | Gate::LeftShift(a, _) | Gate::RightShift(a, _) | Gate::Not(a) => {
                if a == &Component::Wire(wire) {
                    *a = Component::Signal(signal);
                }
            }
        }
    }

    pub fn run(self) -> Option<Signal> {
        use Component::Signal as S;
        match self {
            Gate::Signal(S(a)) => Some(a),
            Gate::And(S(a), S(b)) => Some(a & b),
            Gate::Or(S(a), S(b)) => Some(a | b),
            Gate::LeftShift(S(a), b) => Some(a << b),
            Gate::RightShift(S(a), b) => Some(a >> b),
            Gate::Not(S(a)) => Some(!a),
            _ => None,
        }
    }

    pub fn depends_on(self, wire: WireId) -> bool {
        self.wire_dependency().contains(&Some(wire))
    }
}

impl Component {
    pub fn from_str(str: &str) -> Option<Self> {
        str.parse()
            .ok()
            .map(Self::Signal)
            .or_else(|| WireId::from_lowercase(str).map(Self::Wire))
    }

    pub fn dependency(self) -> Option<WireId> {
        match self {
            Component::Wire(w) => Some(w),
            Component::Signal(_) => None,
        }
    }
}

impl WireId {
    pub fn from_lowercase(letters: &str) -> Option<Self> {
        const BASE: usize = b'a'.abs_diff(b'z') as usize + 1;
        let mut sum = 0usize;
        for c in letters.chars() {
            let byte = (c as usize).checked_sub('a' as usize)?;
            if byte >= BASE {
                return None;
            }
            sum = sum.checked_mul(BASE)?.checked_add(byte + 1)?;
        }
        NonZeroUsize::new(sum).map(Self)
    }
}
