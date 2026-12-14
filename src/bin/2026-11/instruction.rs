use crate::{Condition, Range};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum InstructionKind {
    AddTo,
    SubFrom,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Instruction {
    kind: InstructionKind,
    value: isize,
    condition: Condition,
}

impl Instruction {
    pub fn new(kind: InstructionKind, value: isize, condition: Condition) -> Self {
        Self {
            kind,
            value,
            condition,
        }
    }

    fn apply_unconditional(&self, value: isize) -> isize {
        match self.kind {
            InstructionKind::AddTo => value + self.value,
            InstructionKind::SubFrom => self.value - value,
        }
    }

    pub fn execute(&self, value: isize) -> isize {
        if self.condition.check(value) {
            self.apply_unconditional(value)
        } else {
            value
        }
    }

    pub fn execute_range(&self, range: Range) -> impl Iterator<Item = Range> {
        let (selected, untouched) = self.condition.split(range);
        let affected = selected.map(|r| {
            let (a, b) = (
                self.apply_unconditional(*r.start()),
                self.apply_unconditional(*r.end()),
            );
            a.min(b)..=a.max(b)
        });
        [affected, untouched].into_iter().flatten()
    }
}
