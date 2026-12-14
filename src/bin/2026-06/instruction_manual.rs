use crate::Light;
use aoc::Point;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::num::NonZeroUsize;

// Each light is connected orthogonally
const MAX_CONNECTIONS: usize = 4;

#[derive(Default)]
pub struct InstructionManual(HashMap<Light, [Option<Light>; MAX_CONNECTIONS]>);

impl InstructionManual {
    pub fn add_double_connection(&mut self, a: Light, b: Light) {
        self.add_single_connection(a, b);
        self.add_single_connection(b, a);
    }

    fn add_single_connection(&mut self, from: Light, to: Light) {
        *self
            .0
            .entry(from)
            .or_default()
            .iter_mut()
            .find(|opt| opt.is_none() || **opt == Some(to))
            .expect("max capacity exceeded") = Some(to);
    }

    fn connections_from(&self, from: Light) -> impl Iterator<Item = Light> {
        self.0.get(&from).copied().into_iter().flatten().flatten()
    }

    fn distances_from(&self, light: Light) -> HashMap<Light, usize> {
        let mut distances = HashMap::with_capacity(self.0.len());
        distances.insert(light, 0);
        let mut frontier = vec![light];
        let mut distance = 1;

        while !frontier.is_empty() {
            let mut next = Vec::new();
            for light in frontier.into_iter().flat_map(|l| self.connections_from(l)) {
                if let Entry::Vacant(e) = distances.entry(light) {
                    e.insert(distance);
                    next.push(light);
                }
            }
            frontier = next;
            distance += 1;
        }
        distances
    }

    fn get_corners(&self) -> [Light; 4] {
        let mut corners = Vec::<Light>::with_capacity(4);
        for (&l, conn) in &self.0 {
            if conn.iter().filter(|opt| opt.is_some()).count() == 2 {
                corners.push(l);
            }
        }
        corners.try_into().expect("expected a rectangular grid")
    }

    pub fn get_center(&self) -> Light {
        let [first, rest @ ..] = self.get_corners();
        let equidistant_from_corners = rest.iter().map(|&l| self.distances_from(l)).fold(
            self.distances_from(first),
            |mut acc, distances| {
                acc.retain(|l, d| distances.get(l) == Some(d));
                acc
            },
        );

        let mut it = equidistant_from_corners.into_keys();
        let (Some(center), None) = (it.next(), it.next()) else {
            panic!("expected exactly one center");
        };
        center
    }

    pub fn get_light_coordinates_from_anchors(&self, light: Light, anchors: [Point; 3]) -> Point {
        let [a, rest @ ..] = self.get_corners();
        let dist_a = self.distances_from(a);

        let mut others = rest.map(|corner| (dist_a[&corner], corner));
        others.sort_unstable();
        let (ab, b) = others[0];
        let dist_b = self.distances_from(b);

        let local_coords = |l: Light| -> Point {
            let (Some(al), Some(bl)) = (dist_a.get(&l), dist_b.get(&l)) else {
                panic!("l is not in the grid")
            };
            // al = x + y
            // bl = ab - x + y
            // <=>
            // x = al - y
            // bl = ab - al + 2y
            // <=>
            let y = (bl + al - ab) / 2;
            let x = al - y;
            Point::new(x.cast_signed(), y.cast_signed())
        };

        let [a1, a2, a3] = anchors;
        let [l1, l2, l3] = [
            Light::new(NonZeroUsize::new(1).unwrap()),
            Light::new(NonZeroUsize::new(2).unwrap()),
            Light::new(NonZeroUsize::new(3).unwrap()),
        ]
        .map(local_coords);

        for flipped in [false, true] {
            for rotations in 0..4 {
                let world = |p: Point| {
                    let mut v = p - l1;
                    if flipped {
                        v = v.flip_horizontally();
                    }
                    for _ in 0..rotations {
                        v = v.rotate_clockwise();
                    }
                    a1 + v
                };
                if world(l2) == a2 && world(l3) == a3 {
                    return world(local_coords(light));
                }
            }
        }

        panic!("coordinates not found")
    }
}
