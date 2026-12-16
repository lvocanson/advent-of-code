mod circuit;
mod gate;

use crate::circuit::{Circuit, Instruction};
use crate::gate::{Component, Gate, Signal, WireId};

aoc::main!(signal_from_wire_a, signal_from_b_override);

fn signal_from_wire_a(input: &str) -> Signal {
    Circuit::new(input.lines().map(parse_line))
        .expect("circuit is invalid")
        .get_wire_signal(WireId::from_lowercase("a").unwrap())
        .expect("a is not in circuit")
}

fn signal_from_b_override(input: &str) -> Signal {
    let a_wire = WireId::from_lowercase("a").unwrap();
    let mut instructions = input.lines().map(parse_line).collect::<Vec<_>>();
    let a_signal = Circuit::new(instructions.iter().copied())
        .expect("circuit is invalid")
        .get_wire_signal(a_wire)
        .expect("a is not in circuit");

    let b_wire = WireId::from_lowercase("b").unwrap();
    let pos = instructions
        .iter()
        .position(|i| i.output() == b_wire)
        .expect("cannot override b wire: instruction not found");
    instructions[pos] =
        Instruction::new(Gate::Signal(Component::Signal(a_signal)), b_wire).expect("cannot fail");

    Circuit::new(instructions)
        .expect("circuit is invalid")
        .get_wire_signal(a_wire)
        .expect("a is not in circuit")
}

fn parse_line(line: &str) -> Instruction {
    let (input, output_wire) = line.split_once(" -> ").expect("invalid line construction");
    let input = Gate::from_str(input).expect("invalid input");
    let output = WireId::from_lowercase(output_wire).expect("invalid output");
    Instruction::new(input, output).expect("invalid instruction")
}

#[cfg(test)]
mod tests;
