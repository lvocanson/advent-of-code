mod condition;
mod instruction;
mod software;

use condition::Condition;
use instruction::Instruction;
use instruction::InstructionKind;
use software::Software;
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
    Some(Instruction::new(kind, value, condition))
}

fn parse_software(input: &str) -> Software {
    Software::new(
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

type Range = RangeInclusive<isize>;

#[cfg(test)]
mod tests;
