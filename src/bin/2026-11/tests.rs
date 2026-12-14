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
    412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455, 456,
    459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497, 498, 503,
    504, 507,
];

#[test]
fn parse_add() {
    assert_eq!(
        parse_line("acc = acc + -3"),
        Some(Instruction::new(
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
        Some(Instruction::new(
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
        Some(Instruction::new(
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
        Some(Instruction::new(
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
