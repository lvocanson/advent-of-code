use super::*;

#[test]
fn location_descriptions() {
    let instructions = "\
X is at 123,456
Y is -2,+8 from X
Z is between X and Y";
    assert_eq!(
        find_location_in_instructions("Y", instructions),
        Point::new(121, 464)
    );
    assert_eq!(
        find_location_in_instructions("Z", instructions),
        Point::new(122, 460)
    );
}

#[test]
fn shovel_example() {
    let instructions = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    assert_eq!(
        find_location_in_instructions("SHOVEL", instructions),
        Point::new(10185, 13797)
    );
}
