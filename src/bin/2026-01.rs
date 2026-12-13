use std::cmp::Reverse;
use std::collections::HashMap;

fn main() {
    let input = aoc::input!();
    println!("Most: {}", get_product_of_three_most_common(input));
    println!("Least: {}", get_product_of_three_least_common(input));
}

fn get_product_of_three_most_common(input: &str) -> usize {
    ids_by_frequency(input).iter().take(3).product()
}

fn get_product_of_three_least_common(input: &str) -> usize {
    ids_by_frequency(input).iter().rev().take(3).product()
}

fn ids_by_frequency(input: &str) -> Vec<usize> {
    let mut entries: Vec<(usize, usize)> = count_ids(input).into_iter().collect();
    entries.sort_unstable_by_key(|&(id, n)| (Reverse(n), id));
    entries.into_iter().map(|(id, _)| id).collect()
}

fn count_ids(input: &str) -> HashMap<usize, usize> {
    let mut counts = HashMap::new();
    for s in input.split_whitespace() {
        let id = s.parse().expect("invalid id");
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn three_most_common_example() {
        assert_eq!(get_product_of_three_most_common(EXAMPLE), 186_276);
    }

    #[test]
    fn three_least_common_example() {
        assert_eq!(get_product_of_three_least_common(EXAMPLE), 193_050);
    }
}
