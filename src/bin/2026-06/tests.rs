use super::*;

const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

const EXAMPLE_ANCHORS: [Point; 3] = [Point::new(11, 20), Point::new(10, 22), Point::new(12, 20)];

#[test]
fn middle_of_the_grid_example() {
    assert_eq!(id_middle_of_the_grid(EXAMPLE), 6);
}

#[test]
fn coordinates_of_7_example() {
    assert_eq!(
        get_coordinates_of_id(EXAMPLE, EXAMPLE_ANCHORS, 7),
        Point::new(12, 22)
    );
}

#[test]
fn coordinates_of_anchors_example() {
    for (id, expected) in [
        (1, Point::new(11, 20)),
        (2, Point::new(10, 22)),
        (3, Point::new(12, 20)),
    ] {
        assert_eq!(
            get_coordinates_of_id(EXAMPLE, EXAMPLE_ANCHORS, id),
            expected,
            "light {id}"
        );
    }
}

#[test]
fn coordinates_of_center_example() {
    assert_eq!(
        get_coordinates_of_id(EXAMPLE, EXAMPLE_ANCHORS, 6),
        Point::new(11, 21)
    );
}
