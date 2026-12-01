use std::cmp::Reverse;
use std::collections::HashMap;

fn main() {
    let input = aoc::input!();

    let mut entries: Vec<(usize, usize)> = count_ids(input).into_iter().collect();
    entries.sort_unstable_by_key(|&(id, n)| (Reverse(n), id));

    let three_most: usize = entries.iter().take(3).map(|&(id, _)| id).product();
    let three_least: usize = entries.iter().rev().take(3).map(|&(id, _)| id).product();

    println!("Most: {three_most}");
    println!("Least: {three_least}");
}

fn count_ids(input: &str) -> HashMap<usize, usize> {
    let mut counts = HashMap::new();
    for s in input.split_whitespace() {
        let id = s.parse().expect("invalid id");
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}
