use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::num::NonZeroUsize;

fn main() {
    let input = aoc::input!();
    println!("id in middle: {}", get_id_middle_of_the_grid(input));
    let xy = get_coordinates_of_id(input, [(47, 30), (29, 59), (56, 35)], 2026);
    println!("coordinates of 2026: {},{}", xy.0, xy.1);
}

fn get_id_middle_of_the_grid(input: &str) -> usize {
    parse_manual(input)
        .expect("invalid input")
        .get_center()
        .id()
}

fn get_coordinates_of_id(input: &str, anchors: [(usize, usize); 3], id: usize) -> (usize, usize) {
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

    fn get_light_coordinates_from_anchors(
        &self,
        light: Light,
        anchors: [(usize, usize); 3],
    ) -> (usize, usize) {
        let [a, rest @ ..] = self.get_corners();
        let dist_a = self.distances_from(a);

        let mut others = rest.map(|corner| (dist_a[&corner], corner));
        others.sort_unstable();
        let (ab, b) = others[0];
        let dist_b = self.distances_from(b);

        let local_coords = |l: Light| -> (isize, isize) {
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
            (x as isize, y as isize)
        };

        fn orient(mut p: (isize, isize), rotations: u8, flipped: bool) -> (isize, isize) {
            if flipped {
                p = (-p.0, p.1);
            }
            for _ in 0..rotations {
                p = (-p.1, p.0);
            }
            p
        }

        let lights = [
            Light::new(NonZeroUsize::new(1).unwrap()),
            Light::new(NonZeroUsize::new(2).unwrap()),
            Light::new(NonZeroUsize::new(3).unwrap()),
        ];
        let [a1, a2, a3] = anchors.map(|(x, y)| (x as isize, y as isize));

        for flipped in [false, true] {
            for rotations in 0..4 {
                let [l1, l2, l3] = lights.map(|l| orient(local_coords(l), rotations, flipped));
                let translate = |xy: (isize, isize)| -> (isize, isize) {
                    (xy.0 + a1.0 - l1.0, xy.1 + a1.1 - l1.1)
                };
                if translate(l2) == a2 && translate(l3) == a3 {
                    let lc = translate(orient(local_coords(light), rotations, flipped));
                    return (lc.0 as usize, lc.1 as usize);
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

    const EXAMPLE_ANCHORS: [(usize, usize); 3] = [(11, 20), (10, 22), (12, 20)];

    #[test]
    fn middle_of_the_grid_example() {
        assert_eq!(get_id_middle_of_the_grid(EXAMPLE), 6);
    }

    #[test]
    fn coordinates_of_7_example() {
        assert_eq!(get_coordinates_of_id(EXAMPLE, EXAMPLE_ANCHORS, 7), (12, 22));
    }

    #[test]
    fn coordinates_of_anchors_example() {
        for (id, expected) in [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))] {
            assert_eq!(
                get_coordinates_of_id(EXAMPLE, EXAMPLE_ANCHORS, id),
                expected,
                "light {id}"
            );
        }
    }

    #[test]
    fn coordinates_of_center_example() {
        assert_eq!(get_coordinates_of_id(EXAMPLE, EXAMPLE_ANCHORS, 6), (11, 21));
    }
}
