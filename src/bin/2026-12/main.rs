mod door;
mod room_definition;
mod tile;
mod travel_costs;
mod workshop;
mod workshop_schematic;

use aoc::{Direction, Grid};
use door::Door;
use room_definition::RoomDefinition;
use tile::Tile;
use travel_costs::TravelCosts;
use workshop::Workshop;
use workshop_schematic::WorkshopSchematic;

aoc::main!(steps_to_cross);

fn steps_to_cross(input: &str) -> usize {
    get_number_of_steps_to_cross_horizontally(input, RoomName::from('T'), 8)
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct RoomName(char);

impl From<char> for RoomName {
    fn from(value: char) -> Self {
        Self(value)
    }
}

fn parse_room_name(str: &str) -> Option<RoomName> {
    Some(
        str.strip_prefix("Room \"")?
            .strip_suffix("\":")?
            .parse::<char>()
            .ok()?
            .into(),
    )
}

fn parse_schematic(input: &str) -> WorkshopSchematic {
    let mut schematic = WorkshopSchematic::new();
    for room_definition in input.split("\n\n\n") {
        let mut it = room_definition.split("\n\n");
        let name =
            parse_room_name(it.next().expect("missing room name")).expect("invalid room name");
        let recursive = it
            .next()
            .expect("missing recursive definition")
            .parse::<Grid<_>>()
            .expect("invalid recursive definition")
            .try_into()
            .expect("recursive is not a square room");
        let mundane = it
            .next()
            .expect("missing mundane definition")
            .parse::<Grid<_>>()
            .expect("invalid mundane definition")
            .try_into()
            .expect("mundane is not a square room");
        assert_eq!(it.next(), None, "was not expecting additional data");

        let definition = RoomDefinition::new(recursive, mundane)
            .expect("recursive and mundane are not the same size");
        schematic
            .add_room(name, definition)
            .expect("duplicate room or wrong size");
    }
    schematic
}

fn get_number_of_steps_to_cross_horizontally(
    input: &str,
    room: RoomName,
    expansions: u32,
) -> usize {
    parse_schematic(input)
        .deploy_workshop(room, expansions)
        .expect("cannot deploy with this room")
        .recursive_travel_costs()
        .get_shortest(Direction::Left, Direction::Right)
        .expect("no path for crossing")
}

#[cfg(test)]
mod tests;
