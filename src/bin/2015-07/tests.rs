use super::*;

fn wire(name: &str) -> WireId {
    WireId::from_lowercase(name).unwrap()
}

fn w(name: &str) -> Component {
    Component::Wire(wire(name))
}

fn s(signal: Signal) -> Component {
    Component::Signal(signal)
}

#[test]
fn parse_line_examples() {
    let examples = [
        ("123 -> x", Gate::Signal(s(123)), "x"),
        ("x AND y -> z", Gate::And(w("x"), w("y")), "z"),
        ("p LSHIFT 2 -> q", Gate::LeftShift(w("p"), 2), "q"),
        ("NOT e -> f", Gate::Not(w("e")), "f"),
        ("lx -> a", Gate::Signal(w("lx")), "a"),
        ("1 AND io -> ip", Gate::And(s(1), w("io")), "ip"),
    ];
    for (line, input, output) in examples {
        let expected = Instruction::new(input, wire(output)).unwrap();
        assert_eq!(parse_line(line), expected, "{line}");
    }
}

#[test]
fn simple_circuit_example() {
    let input = "123 -> x\n\
                 456 -> y\n\
                 x AND y -> d\n\
                 x OR y -> e\n\
                 x LSHIFT 2 -> f\n\
                 y RSHIFT 2 -> g\n\
                 NOT x -> h\n\
                 NOT y -> i";
    let circuit = Circuit::new(input.lines().map(parse_line)).expect("circuit is invalid");

    let expected = [
        ("d", 72),
        ("e", 507),
        ("f", 492),
        ("g", 114),
        ("h", 65412),
        ("i", 65079),
        ("x", 123),
        ("y", 456),
    ];
    for (name, signal) in expected {
        assert_eq!(
            circuit.get_wire_signal(wire(name)),
            Some(signal),
            "wire {name}"
        );
    }
}
