use super::*;

const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";

fn workshop(expansions: u32) -> Workshop {
    parse_schematic(EXAMPLE)
        .deploy_workshop(RoomName::from('T'), expansions)
        .expect("missing rooms")
}

#[test]
fn steps_to_cross_without_expansion() {
    assert_eq!(
        get_number_of_steps_to_cross_horizontally(EXAMPLE, RoomName::from('T'), 0),
        40
    );
}

#[test]
fn workshop_size_without_expansion() {
    assert_eq!(workshop(0).tile_grid_size(), 25);
}

#[test]
fn workshop_size_after_one_expansion() {
    assert_eq!(workshop(1).tile_grid_size(), 125);
}

#[test]
fn workshop_size_after_eight_expansions() {
    assert_eq!(workshop(8).tile_grid_size(), 9_765_625);
}

#[test]
fn steps_to_cross_after_eight_expansions() {
    assert_eq!(
        get_number_of_steps_to_cross_horizontally(EXAMPLE, RoomName::from('T'), 8),
        19_472_200
    );
}
