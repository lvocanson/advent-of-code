use std::num::NonZeroUsize;
use std::ops::RangeInclusive;

aoc::main!(location_id_of_2026, ids_producing_2026);

fn location_id_of_2026(input: &str) -> isize {
    get_location_id(input, 2026)
}

fn ids_producing_2026(input: &str) -> usize {
    get_number_of_id_producing(input, 2026)
}

fn parse_line(line: &str) -> Option<Instruction> {
    let line = line.strip_prefix("acc = ")?;
    let (instruction, condition) = line.split_once(" if acc ").unwrap_or((line, ""));
    let (kind, value) = if let Some(value) = instruction.strip_prefix("acc + ") {
        (InstructionKind::AddTo, value.parse().ok()?)
    } else {
        let value = instruction.strip_suffix(" - acc")?;
        (InstructionKind::SubFrom, value.parse().ok()?)
    };
    let condition = if condition.is_empty() {
        Condition::Unconditional
    } else if let Some(value) = condition.strip_prefix("< ") {
        Condition::LessThan(value.parse().ok()?)
    } else {
        let value = condition.strip_prefix("> ")?;
        Condition::GreaterThan(value.parse().ok()?)
    };
    Some(Instruction {
        kind,
        value,
        condition,
    })
}

fn parse_software(input: &str) -> Software {
    Software(
        input
            .lines()
            .map(|line| parse_line(line).expect("invalid line"))
            .collect(),
    )
}

fn get_location_id(input: &str, item: isize) -> isize {
    parse_software(input).get_item(item)
}

fn get_number_of_id_producing(input: &str, item: isize) -> usize {
    let search_range = (isize::MIN / 2)..=(isize::MAX / 2);
    parse_software(input)
        .get_spans(search_range)
        .iter()
        .find_map(|(r, c)| r.contains(&item).then_some(c.get()))
        .unwrap_or(0)
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Instruction {
    kind: InstructionKind,
    value: isize,
    condition: Condition,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum InstructionKind {
    AddTo,
    SubFrom,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Condition {
    Unconditional,
    LessThan(isize),
    GreaterThan(isize),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Software(Box<[Instruction]>);

type Range = RangeInclusive<isize>;

impl Instruction {
    fn apply_unconditional(&self, value: isize) -> isize {
        match self.kind {
            InstructionKind::AddTo => value + self.value,
            InstructionKind::SubFrom => self.value - value,
        }
    }

    fn execute(&self, value: isize) -> isize {
        if self.condition.check(value) {
            self.apply_unconditional(value)
        } else {
            value
        }
    }

    fn execute_range(&self, range: Range) -> impl Iterator<Item = Range> {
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

fn intersect(a: &Range, b: &Range) -> Option<Range> {
    let start = *a.start().max(b.start());
    let end = *a.end().min(b.end());
    (start <= end).then_some(start..=end)
}

impl Condition {
    fn check(self, value: isize) -> bool {
        match self {
            Self::Unconditional => true,
            Self::LessThan(i) => value < i,
            Self::GreaterThan(i) => value > i,
        }
    }

    fn split(self, range: Range) -> (Option<Range>, Option<Range>) {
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

impl Software {
    fn get_item(&self, location_id: isize) -> isize {
        self.0.iter().fold(location_id, |acc, i| i.execute(acc))
    }

    fn get_spans(&self, range: Range) -> Vec<(Range, NonZeroUsize)> {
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

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    const PRODUCING_2026: [isize; 40] = [
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455,
        456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497,
        498, 503, 504, 507,
    ];

    fn instruction(kind: InstructionKind, value: isize, condition: Condition) -> Instruction {
        Instruction {
            kind,
            value,
            condition,
        }
    }

    #[test]
    fn parse_add() {
        assert_eq!(
            parse_line("acc = acc + -3"),
            Some(instruction(
                InstructionKind::AddTo,
                -3,
                Condition::Unconditional
            ))
        );
    }

    #[test]
    fn parse_sub() {
        assert_eq!(
            parse_line("acc = 93 - acc"),
            Some(instruction(
                InstructionKind::SubFrom,
                93,
                Condition::Unconditional
            ))
        );
    }

    #[test]
    fn parse_less_than() {
        assert_eq!(
            parse_line("acc = acc + 10 if acc < 100"),
            Some(instruction(
                InstructionKind::AddTo,
                10,
                Condition::LessThan(100)
            ))
        );
    }

    #[test]
    fn parse_greater_than() {
        assert_eq!(
            parse_line("acc = 2109 - acc if acc > 1055"),
            Some(instruction(
                InstructionKind::SubFrom,
                2109,
                Condition::GreaterThan(1055)
            ))
        );
    }

    #[test]
    fn parse_invalid() {
        assert_eq!(parse_line("acc = acc * 2"), None);
        assert_eq!(parse_line("acc = acc + 1 if acc == 3"), None);
    }

    #[test]
    fn add_then_sub() {
        assert_eq!(parse_software("acc = acc + -3").get_item(11), 8);
        assert_eq!(
            parse_software("acc = acc + -3\nacc = 93 - acc").get_item(11),
            85
        );
    }

    #[test]
    fn condition_stops_execution() {
        let line = "acc = acc + 10 if acc < 100";
        assert_eq!(parse_software(line).get_item(90), 100);
        assert_eq!(parse_software(&format!("{line}\n{line}")).get_item(90), 100);
    }

    #[test]
    fn pi_location_example() {
        assert_eq!(get_location_id(EXAMPLE, 2026), 3545);
    }

    #[test]
    fn listed_ids_produce_2026() {
        let software = parse_software(EXAMPLE);
        for id in PRODUCING_2026 {
            assert_eq!(software.get_item(id), 2026, "location {id}");
        }
    }

    #[test]
    fn number_of_ids_producing_2026_example() {
        assert_eq!(get_number_of_id_producing(EXAMPLE, 2026), 40);
    }
}
