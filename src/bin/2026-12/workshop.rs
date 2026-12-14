use crate::{Door, RoomDefinition, RoomName, TravelCosts, WorkshopSchematic};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub struct Workshop {
    rooms: HashMap<RoomName, RoomDefinition>,
    instance: RoomName,
    expansions: u32,
}

impl Workshop {
    pub fn deploy(
        schematic: &WorkshopSchematic,
        instance: RoomName,
        expansions: u32,
    ) -> Option<Self> {
        let mut deps = vec![instance];
        let mut rooms = HashMap::new();
        while let Some(dep) = deps.pop() {
            if rooms.contains_key(&dep) {
                continue;
            }

            let room = schematic.room(dep)?;
            rooms.insert(dep, room.clone());
            deps.extend(
                room.recursive_deployment_deps()
                    .filter(|dep| !rooms.contains_key(dep)),
            );
        }
        Some(Self {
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
                    match prev_grid.neighbour_index(i, rd.direction()) {
                        Some(n) => {
                            if let Some(&v) = ids.get(&(n, rd.opposite())) {
                                adj[u].push((v, 1)); // Step into neighbour costs 1
                            }
                        }
                        None => {
                            let p = prev_grid.index_to_point(i);
                            let tile_idx = if rd.direction().is_vertical() {
                                p.x.cast_unsigned()
                            } else {
                                p.y.cast_unsigned()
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
    pub fn tile_grid_size(&self) -> usize {
        self.room_size().pow(self.expansions + 2)
    }

    pub fn recursive_travel_costs(&self) -> TravelCosts {
        self.recursive_travel_costs_at(self.expansions)
            .remove(&self.instance)
            .expect("instance is not in rooms")
    }
}
