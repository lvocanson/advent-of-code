mod button;

use button::Button;
use std::collections::HashSet;

aoc::main!(
    sum_combinations_of_at_most_three_presses,
    sum_combinations_of_any_number_of_presses
);

fn sum_combinations_of_at_most_three_presses(input: &str) -> usize {
    let buttons = parse_buttons(input);
    let mut numbers = HashSet::new();
    let display = 0;
    numbers.insert(display);

    for button in &buttons {
        let display = button.press(display);
        numbers.insert(display);

        for button in &buttons {
            let display = button.press(display);
            numbers.insert(display);

            for button in &buttons {
                let display = button.press(display);
                numbers.insert(display);
            }
        }
    }

    numbers.into_iter().sum()
}

fn sum_combinations_of_any_number_of_presses(input: &str) -> usize {
    const MAX_DISPLAY: usize = 9999;
    let buttons = parse_buttons(input);
    let mut numbers = [false; MAX_DISPLAY + 1];
    let mut dfs_nums = vec![0];
    let mut sum = 0;

    while let Some(n) = dfs_nums.pop() {
        for button in &buttons {
            let result = button.press(n);
            if result <= MAX_DISPLAY && !numbers[result] {
                numbers[result] = true;
                sum += result;
                dfs_nums.push(result);
            }
        }
    }
    sum
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|s| Button::new(s).expect("Invalid button"))
        .collect()
}

#[cfg(test)]
mod tests;
