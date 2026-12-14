use super::*;

fn press_all(buttons: &str) -> usize {
    buttons
        .split_whitespace()
        .map(|s| Button::new(s).expect("invalid button"))
        .fold(0, |acc, b| b.press(acc))
}

macro_rules! press_tests {
    ($($name:ident: $buttons:literal => $expected:literal,)*) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(press_all($buttons), $expected);
            }
        )*
    };
}

press_tests! {
    display_0: "" => 0,
    display_1: "[9] [oct] [bksp]" => 1,
    display_2: "[9] [/2] [/2]" => 2,
    display_4: "[9] [/2]" => 4,
    display_5: "[9] [oct] [/2]" => 5,
    display_8: "[9] [*9] [bksp]" => 8,
    display_9: "[9]" => 9,
    display_11: "[9] [oct]" => 11,
    display_13: "[9] [oct] [oct]" => 13,
    display_36: "[9] [/2] [*9]" => 36,
    display_40: "[9] [*9] [/2]" => 40,
    display_49: "[9] [9] [/2]" => 49,
    display_81: "[9] [*9]" => 81,
    display_89: "[9] [*9] [1->9]" => 89,
    display_99: "[9] [9]" => 99,
    display_119: "[9] [oct] [9]" => 119,
    display_121: "[9] [*9] [oct]" => 121,
    display_143: "[9] [9] [oct]" => 143,
    display_729: "[9] [*9] [*9]" => 729,
    display_819: "[9] [*9] [9]" => 819,
    display_891: "[9] [9] [*9]" => 891,
    display_999: "[9] [9] [9]" => 999,
}

#[test]
fn sum_of_3_example() {
    assert_eq!(
        sum_combinations_of_at_most_three_presses("[9] [*9] [/2] [1->9] [oct] [bksp]"),
        4268
    );
}
#[test]
fn sum_of_any_example() {
    assert_eq!(
        sum_combinations_of_any_number_of_presses("[9] [*9] [/2] [1->9] [oct] [bksp]"),
        35_332_647
    );
}
