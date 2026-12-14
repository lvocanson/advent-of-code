use crate::{Instruction, Range};
use std::num::NonZeroUsize;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Software(Box<[Instruction]>);

impl Software {
    pub fn new(instructions: Box<[Instruction]>) -> Self {
        Self(instructions)
    }

    pub fn get_item(&self, location_id: isize) -> isize {
        self.0.iter().fold(location_id, |acc, i| i.execute(acc))
    }

    pub fn get_spans(&self, range: Range) -> Vec<(Range, NonZeroUsize)> {
        let mut spans = vec![(range, NonZeroUsize::new(1).unwrap())];

        for instruction in &self.0 {
            for (range, count) in std::mem::take(&mut spans) {
                spans.extend(instruction.execute_range(range).map(|r| (r, count)));
            }

            if !spans.is_sorted_by(|a, b| a.0.end() < b.0.start()) {
                let mut frontiers: Vec<_> = spans
                    .iter()
                    .flat_map(|(r, _)| [*r.start(), *r.end() + 1])
                    .collect();
                frontiers.sort_unstable();
                frontiers.dedup();
                spans = frontiers
                    .windows(2)
                    .map(|w| w[0]..=w[1] - 1)
                    .filter_map(|range| {
                        NonZeroUsize::new(
                            spans
                                .iter()
                                .filter(|(r, _)| r.contains(range.start()))
                                .map(|(_, c)| c.get())
                                .sum(),
                        )
                        .map(|count| (range, count))
                    })
                    .collect();
            }
        }

        spans
    }
}
