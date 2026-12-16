use crate::gate::{Gate, Signal, WireId};
use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
pub struct Circuit(HashMap<WireId, Signal>);

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct Instruction {
    input: Gate,
    output: WireId,
}

impl Circuit {
    pub fn new(instructions: impl IntoIterator<Item = Instruction>) -> Option<Self> {
        let mut source = instructions.into_iter().collect::<VecDeque<_>>();
        let mut signals = HashMap::<WireId, Signal>::new();

        let mut loop_guard = 0;
        while let Some(i) = source.pop_front() {
            if let Some(signal) = i.input().run() {
                let wire = i.output();
                let prev = signals.insert(wire, signal);
                for s in &mut source {
                    s.input.replace_dependency(wire, signal);
                }

                if prev.is_some() {
                    return None; // wire cannot have two sources
                }
                loop_guard = 0;
            } else if loop_guard > source.len() {
                return None; // interdependent instructions remaining
            } else {
                source.push_back(i);
                loop_guard += 1;
            }
        }

        Some(Self(signals))
    }

    pub fn get_wire_signal(&self, wire: WireId) -> Option<Signal> {
        self.0.get(&wire).copied()
    }
}

impl Instruction {
    pub fn new(input: Gate, output: WireId) -> Option<Self> {
        if input.depends_on(output) {
            None
        } else {
            Some(Self { input, output })
        }
    }

    pub fn input(self) -> Gate {
        self.input
    }

    pub fn output(self) -> WireId {
        self.output
    }
}
