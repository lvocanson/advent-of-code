use std::cmp::Reverse;

#[derive(Copy, Clone, Eq, PartialEq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn main() {
    let input = aoc::input!();
    println!("Distance: {}", distance_for(input));
    println!("Furthest distance: {}", furthest_swapping(input));
}

fn distance_for(input: &str) -> usize {
    waypoint_dist(input.chars().filter_map(Waypoint::new))
}

fn furthest_swapping(input: &str) -> usize {
    let mut input: Vec<Waypoint> = input.chars().filter_map(Waypoint::new).collect();
    input.sort_unstable_by_key(|&x| Reverse(Waypoint::Red.distance_to(x)));
    waypoint_dist(input.into_iter())
}

fn waypoint_dist(iter: impl Iterator<Item = Waypoint>) -> usize {
    iter.scan(Waypoint::Red, |state, w| {
        let dist = state.distance_to(w);
        *state = w;
        Some(dist)
    })
    .sum()
}

impl Waypoint {
    fn new(c: char) -> Option<Self> {
        match c {
            'r' => Some(Waypoint::Red),
            'o' => Some(Waypoint::Orange),
            'y' => Some(Waypoint::Yellow),
            'g' => Some(Waypoint::Green),
            'b' => Some(Waypoint::Blue),
            'v' => Some(Waypoint::Violet),
            _ => None,
        }
    }

    fn distance_to(self, next: Waypoint) -> usize {
        fn idx(w: Waypoint) -> usize {
            match w {
                Waypoint::Red => 0,
                Waypoint::Orange => 1,
                Waypoint::Yellow => 2,
                Waypoint::Green => 3,
                Waypoint::Blue => 4,
                Waypoint::Violet => 5,
            }
        }
        const MAX: usize = 6;

        let current = idx(self);
        let next = idx(next);
        if current < next {
            next - current
        } else {
            // wrap around
            MAX + next - current
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_for_obbvb() {
        assert_eq!(distance_for("obbvb"), 16);
    }

    #[test]
    fn distance_for_roygbv() {
        assert_eq!(distance_for("roygbv"), 11);
    }

    #[test]
    fn distance_for_vbgyor() {
        assert_eq!(distance_for("vbgyor"), 30);
    }

    #[test]
    fn distance_for_vvvvvv() {
        assert_eq!(distance_for("vvvvvv"), 35);
    }

    #[test]
    fn furthest_swapping_rybryb() {
        assert_eq!(furthest_swapping("rybryb"), 32);
    }

    #[test]
    fn furthest_swapping_vrvbvg() {
        assert_eq!(furthest_swapping("vrvbvg"), 33);
    }

    #[test]
    fn furthest_swapping_groovyyoyo() {
        assert_eq!(furthest_swapping("groovyyoyo"), 55);
    }

    #[test]
    fn furthest_swapping_roygbv_x3() {
        assert_eq!(furthest_swapping("roygbvroygbvroygbv"), 103);
    }
}
