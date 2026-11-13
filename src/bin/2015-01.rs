fn main() {
    let input = aoc::input!();
    println!("Floor: {}", floor(input));
    println!("Basement pos: {}", basement_pos(input));
}

fn floor(input: &str) -> i32 {
    input.chars().fold(0, |acc, c| match c {
        '(' => acc + 1,
        ')' => acc - 1,
        _ => acc,
    })
}

fn basement_pos(input: &str) -> usize {
    input
        .chars()
        .scan(0, |acc, c| {
            *acc += match c {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            Some(*acc)
        })
        .position(|acc| acc < 0)
        .map(|i| i + 1) // First index is 1
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_0() {
        assert_eq!(floor("(())"), 0);
        assert_eq!(floor("()()"), 0);
    }

    #[test]
    fn floor_3() {
        assert_eq!(floor("((("), 3);
        assert_eq!(floor("(()(()("), 3);
        assert_eq!(floor("))((((("), 3);
    }

    #[test]
    fn floor_minus_1() {
        assert_eq!(floor("())"), -1);
        assert_eq!(floor("))("), -1);
    }

    #[test]
    fn floor_minus_3() {
        assert_eq!(floor(")))"), -3);
        assert_eq!(floor(")())())"), -3);
    }

    #[test]
    fn basement_pos_1() {
        assert_eq!(basement_pos(")"), 1);
    }

    #[test]
    fn basement_pos_5() {
        assert_eq!(basement_pos("()())"), 5);
    }
}
