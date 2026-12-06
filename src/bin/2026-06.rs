use aoc::{Point, Vector};
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::num::NonZeroUsize;

fn main() {
    let input = aoc::input!();
    println!("id in middle: {}", get_id_middle_of_the_grid(input));
    let xy = get_coordinates_of_id(
        input,
        [Point::new(47, 30), Point::new(29, 59), Point::new(56, 35)],
        2026,
    );
    println!("coordinates of 2026: {},{}", xy.x, xy.y);
}

fn get_id_middle_of_the_grid(input: &str) -> usize {
    parse_manual(input)
        .expect("invalid input")
        .get_center()
        .id()
}

fn get_coordinates_of_id(input: &str, anchors: [Point; 3], id: usize) -> Point {
    parse_manual(input)
        .expect("invalid input")
        .get_light_coordinates_from_anchors(
            Light::new(NonZeroUsize::new(id).expect("invalid id")),
            anchors,
        )
}

fn parse_manual(input: &str) -> Option<InstructionManual> {
    let mut manual = InstructionManual::default();
    for mut it in input.lines().map(|s| s.split(['-', ','])) {
        let id = Light::parse(it.next()?)?;
        for conn in it {
            manual.add_double_connection(id, Light::parse(conn)?);
        }
    }
    Some(manual)
}

// Each light is connected orthogonally
const MAX_CONNECTIONS: usize = 4;

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
struct Light(NonZeroUsize);

#[derive(Default)]
struct InstructionManual(HashMap<Light, [Option<Light>; MAX_CONNECTIONS]>);

impl Light {
    fn new(l: NonZeroUsize) -> Self {
        Self(l)
    }
    fn parse(s: &str) -> Option<Self> {
        Some(Self(s.parse().ok()?))
    }

    fn id(self) -> usize {
        self.0.get()
    }
}

impl InstructionManual {
    fn add_double_connection(&mut self, a: Light, b: Light) {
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
            .expect("max capacity exceeded") = Some(to)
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
        for (&l, conn) in self.0.iter() {
            if conn.iter().filter(|opt| opt.is_some()).count() == 2 {
                corners.push(l);
            }
        }
        corners.try_into().expect("expected a rectangular grid")
    }

    fn get_center(&self) -> Light {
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

    fn get_light_coordinates_from_anchors(&self, light: Light, anchors: [Point; 3]) -> Point {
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
            Point::new(x as isize, y as isize)
        };

        fn orient(mut v: Vector, rotations: u8, flipped: bool) -> Vector {
            if flipped {
                v = v.flip_horizontally();
            }
            for _ in 0..rotations {
                v = v.rotate_clockwise();
            }
            v
        }

        let [a1, a2, a3] = anchors;
        let [l1, l2, l3] = [
            Light::new(NonZeroUsize::new(1).unwrap()),
            Light::new(NonZeroUsize::new(2).unwrap()),
            Light::new(NonZeroUsize::new(3).unwrap()),
        ]
        .map(local_coords);

        for flipped in [false, true] {
            for rotations in 0..4 {
                let world = |p: Point| a1 + orient(p - l1, rotations, flipped);
                if world(l2) == a2 && world(l3) == a3 {
                    return world(local_coords(light));
                }
            }
        }

        panic!("coordinates not found")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    const EXAMPLE_ANCHORS: [Point; 3] =
        [Point::new(11, 20), Point::new(10, 22), Point::new(12, 20)];

    #[test]
    fn middle_of_the_grid_example() {
        assert_eq!(get_id_middle_of_the_grid(EXAMPLE), 6);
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
}
