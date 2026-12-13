use aoc::{Direction, Grid, Point, SquareGrid};
use std::cmp::Reverse;
use std::collections::hash_map::Entry;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

fn main() {
    let input = aoc::input!();
    println!(
        "Steps: {}",
        get_number_of_steps_to_cross_horizontally(input, RoomName('T'), 8)
    );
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

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
struct RoomName(char);

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Tile {
    Wall,
    EmptySpace,
}

type MundaneRoom = SquareGrid<Tile>;
type RecursiveRoom = SquareGrid<RoomName>;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
struct Door {
    direction: Direction,
    index: usize, // from top or left
}

struct TravelCosts(HashMap<(Door, Door), usize>);

#[derive(Clone, Debug)]
struct RoomDefinition {
    recursive: RecursiveRoom,
    mundane: MundaneRoom,
}

#[derive(Default, Debug)]
struct WorkshopSchematic {
    rooms: HashMap<RoomName, RoomDefinition>,
    size: usize,
}

struct Workshop {
    rooms: HashMap<RoomName, RoomDefinition>,
    instance: RoomName,
    expansions: u32,
}

impl Tile {
    fn is_walkable(self) -> bool {
        match self {
            Tile::Wall => false,
            Tile::EmptySpace => true,
        }
    }
}

impl Door {
    fn new(direction: Direction, index: usize) -> Self {
        Self { direction, index }
    }

    fn direction(self) -> Direction {
        self.direction
    }

    fn index(self) -> usize {
        self.index
    }

    fn opposite(self) -> Self {
        Self::new(self.direction.rev(), self.index)
    }
}

impl TravelCosts {
    fn new() -> Self {
        Self(HashMap::default())
    }

    fn set(&mut self, from: Door, to: Door, cost: usize) {
        self.0
            .entry((from, to))
            .and_modify(|c| *c = (*c).min(cost))
            .or_insert(cost);
    }

    fn iter(&self) -> impl Iterator<Item = (Door, Door, usize)> {
        self.0.iter().map(|(&(f, t), &c)| (f, t, c))
    }

    fn get_shortest(&self, from: Direction, to: Direction) -> Option<usize> {
        self.0
            .iter()
            .filter_map(|((f, t), cost)| {
                (f.direction() == from && t.direction() == to).then_some(cost)
            })
            .min()
            .copied()
    }
}

impl RoomDefinition {
    fn new(
        recursive: RecursiveRoom,
        mundane: MundaneRoom,
    ) -> Result<Self, (RecursiveRoom, MundaneRoom)> {
        if recursive.width() == mundane.width() {
            Ok(Self { recursive, mundane })
        } else {
            Err((recursive, mundane))
        }
    }

    fn size(&self) -> usize {
        self.recursive.width()
    }

    fn recursive(&self) -> &RecursiveRoom {
        &self.recursive
    }

    fn recursive_deployment_deps(&self) -> impl Iterator<Item = RoomName> + use<> {
        self.recursive()
            .iter()
            .copied()
            .collect::<HashSet<_>>()
            .into_iter()
    }

    fn mundane(&self) -> &MundaneRoom {
        &self.mundane
    }

    fn mundane_opening(&self, direction: Direction) -> Point {
        let last_idx = self.size().cast_signed() - 1;
        let middle = (self.size() / 2).cast_signed();
        let point = match direction {
            Direction::Up => Point::new(middle, 0),
            Direction::Down => Point::new(middle, last_idx),
            Direction::Left => Point::new(0, middle),
            Direction::Right => Point::new(last_idx, middle),
        };
        assert!(self.mundane()[point].is_walkable());
        assert!(self.mundane().neighbour(point, direction).is_none());
        point
    }

    fn mundane_travel_cost(&self) -> TravelCosts {
        let mut travel_cost = TravelCosts::new();
        for from in Direction::ALL {
            let beg = self.mundane_opening(from);

            let mut costs = HashMap::with_capacity(self.size());
            let mut bfs = VecDeque::with_capacity(Direction::ALL.len());
            costs.insert(beg, 0);
            bfs.push_back(beg);

            while let Some(p) = bfs.pop_front() {
                let cost = costs[&p] + 1;
                for direction in Direction::ALL {
                    if let Some(n) = self.mundane().neighbour(p, direction)
                        && self.mundane()[n].is_walkable()
                        && let Entry::Vacant(e) = costs.entry(n)
                    {
                        bfs.push_back(n);
                        e.insert(cost);
                    }
                }
            }

            for to in from.others() {
                let end = self.mundane_opening(to);
                if let Some(&c) = costs.get(&end) {
                    travel_cost.set(Door::new(from, 0), Door::new(to, 0), c);
                }
            }
        }

        travel_cost
    }
}

impl WorkshopSchematic {
    fn new() -> Self {
        WorkshopSchematic::default()
    }

    fn add_room(
        &mut self,
        name: RoomName,
        definition: RoomDefinition,
    ) -> Result<(), RoomDefinition> {
        if self.rooms.is_empty() {
            self.size = definition.size();
        }

        if let Entry::Vacant(e) = self.rooms.entry(name)
            && self.size == definition.size()
        {
            e.insert(definition);
            Ok(())
        } else {
            Err(definition)
        }
    }

    fn deploy_workshop(&self, instance: RoomName, expansions: u32) -> Option<Workshop> {
        let mut deps = Vec::with_capacity(self.rooms.len());
        let mut rooms = HashMap::with_capacity(self.rooms.len());
        deps.push(instance);
        while let Some(dep) = deps.pop() {
            if rooms.contains_key(&dep) {
                continue;
            }

            let room = self.rooms.get(&dep)?;
            rooms.insert(dep, room.clone());
            deps.extend(
                room.recursive_deployment_deps()
                    .filter(|dep| !rooms.contains_key(dep)),
            );
        }
        Some(Workshop {
            rooms,
            instance,
            expansions,
        })
    }
}

// Generic at any expansion step
impl Workshop {
    fn room_size(&self) -> usize {
        self.rooms[&self.instance].size()
    }

    fn no_recurse_travel_costs(&self) -> HashMap<RoomName, TravelCosts> {
        self.rooms
            .iter()
            .map(|(&name, definition)| (name, definition.mundane_travel_cost()))
            .collect()
    }

    fn next_recurse_travel_costs(
        &self,
        prev_costs: &HashMap<RoomName, TravelCosts>,
        prev_expansion: u32,
    ) -> HashMap<RoomName, TravelCosts> {
        let room_size = self.room_size();
        let prev_doors = room_size.pow(prev_expansion);

        self.rooms
            .iter()
            .map(|(&next_room, definition)| {
                fn intern(
                    node: Node,
                    ids: &mut HashMap<Node, usize>,
                    nodes: &mut Vec<Node>,
                ) -> usize {
                    *ids.entry(node).or_insert_with(|| {
                        nodes.push(node);
                        nodes.len() - 1
                    })
                }

                type Node = (usize, Door);
                let prev_grid = definition.recursive();
                debug_assert_eq!(prev_grid.width(), room_size);

                let mut ids = HashMap::<Node, usize>::new();
                let mut nodes: Vec<Node> = Vec::new();
                let mut adj: Vec<Vec<(usize, usize)>> = Vec::new();

                for (i, prev_room) in prev_grid.iter().enumerate() {
                    for (from, to, cost) in prev_costs[prev_room].iter() {
                        let a = intern((i, from), &mut ids, &mut nodes);
                        let b = intern((i, to), &mut ids, &mut nodes);
                        adj.resize_with(nodes.len(), Vec::new);
                        adj[a].push((b, cost));
                    }
                }

                let mut doors: Vec<(Door, usize)> = Vec::new();
                for (u, &(i, rd)) in nodes.iter().enumerate() {
                    let p = prev_grid.index_to_point(i);
                    match prev_grid.neighbour(p, rd.direction()) {
                        Some(n) => {
                            let j = prev_grid.point_to_index(n).expect("n is neighbour");
                            if let Some(&v) = ids.get(&(j, rd.opposite())) {
                                adj[u].push((v, 1)); // Step into neighbour costs 1
                            }
                        }
                        None => {
                            let tile_idx = match rd.direction() {
                                Direction::Up | Direction::Down => p.x.cast_unsigned(),
                                Direction::Left | Direction::Right => p.y.cast_unsigned(),
                            };
                            let next_rd =
                                Door::new(rd.direction(), tile_idx * prev_doors + rd.index());
                            doors.push((next_rd, u));
                        }
                    }
                }

                let mut next_costs = TravelCosts::new();
                let mut dist = vec![usize::MAX; adj.len()];
                let mut heap = BinaryHeap::new();
                for &(from, src) in &doors {
                    dist.fill(usize::MAX);
                    dist[src] = 0;
                    heap.push(Reverse((0, src)));
                    while let Some(Reverse((d, u))) = heap.pop() {
                        if d > dist[u] {
                            continue;
                        }
                        for &(v, cost) in &adj[u] {
                            let nd = d + cost;
                            if nd < dist[v] {
                                dist[v] = nd;
                                heap.push(Reverse((nd, v)));
                            }
                        }
                    }
                    for &(to, t) in &doors {
                        if t != src && dist[t] != usize::MAX {
                            next_costs.set(from, to, dist[t]);
                        }
                    }
                }

                (next_room, next_costs)
            })
            .collect()
    }

    fn recursive_travel_costs_at(&self, expansions: u32) -> HashMap<RoomName, TravelCosts> {
        let mut travel_costs = self.no_recurse_travel_costs();
        for i in 0..=expansions {
            travel_costs = self.next_recurse_travel_costs(&travel_costs, i);
        }
        travel_costs
    }
}

// fully expanded
impl Workshop {
    #[cfg(test)]
    fn tile_grid_size(&self) -> usize {
        self.room_size().pow(self.expansions + 2)
    }

    fn recursive_travel_costs(&self) -> TravelCosts {
        self.recursive_travel_costs_at(self.expansions)
            .remove(&self.instance)
            .expect("instance is not in rooms")
    }
}

impl From<char> for RoomName {
    fn from(value: char) -> Self {
        Self(value)
    }
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Wall),
            '.' => Ok(Self::EmptySpace),
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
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
            .deploy_workshop(RoomName('T'), expansions)
            .expect("missing rooms")
    }

    #[test]
    fn steps_to_cross_without_expansion() {
        assert_eq!(
            get_number_of_steps_to_cross_horizontally(EXAMPLE, RoomName('T'), 0),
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
            get_number_of_steps_to_cross_horizontally(EXAMPLE, RoomName('T'), 8),
            19_472_200
        );
    }
}
