use aoc::StrExt;
use std::collections::HashSet;

aoc::main!(nice_string_count, nice_string_v2_count);

fn nice_string_count(input: &str) -> usize {
    input
        .lines()
        .filter(|s| {
            has_3_vowels(s) && contains_letter_twice_in_a_row(s) && !contains_forbidden_string(s)
        })
        .count()
}

fn nice_string_v2_count(input: &str) -> usize {
    input
        .lines()
        .filter(|s| contains_pair_of_letters_twice(s) && contains_letter_around_another(s))
        .count()
}

fn has_3_vowels(s: &str) -> bool {
    const VOWELS: &str = "aeiou";
    s.chars().filter(|c| VOWELS.contains(*c)).nth(2).is_some()
}

fn contains_letter_twice_in_a_row(s: &str) -> bool {
    s.char_windows().any(|[a, b]| a == b)
}

fn contains_forbidden_string(s: &str) -> bool {
    const FORBIDDEN_STRINGS: [&str; 4] = ["ab", "cd", "pq", "xy"];
    FORBIDDEN_STRINGS.iter().any(|f| s.contains(f))
}

fn contains_pair_of_letters_twice(s: &str) -> bool {
    let mut pairs = HashSet::new();
    let mut last_pair = None;
    for pair in s.char_windows::<2>() {
        if Some(pair) == last_pair {
            last_pair = None;
            continue;
        }
        if !pairs.insert(pair) {
            return true;
        }
        last_pair = Some(pair);
    }
    false
}

fn contains_letter_around_another(s: &str) -> bool {
    s.char_windows::<3>().any(|[a, _, b]| a == b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nice_all_rules() {
        assert_eq!(nice_string_count("ugknbfddgicrmopn"), 1);
    }

    #[test]
    fn nice_overlapping_rules() {
        assert_eq!(nice_string_count("aaa"), 1);
    }

    #[test]
    fn naughty_no_double_letter() {
        assert!(!contains_letter_twice_in_a_row("jchzalrnumimnmhp"));
    }

    #[test]
    fn naughty_forbidden_string() {
        assert!(contains_forbidden_string("haegwjzuvuyypxyu"));
    }

    #[test]
    fn naughty_one_vowel() {
        assert!(!has_3_vowels("dvszwmarrgswjxmb"));
    }

    #[test]
    fn nice_string_count_examples() {
        let input = "ugknbfddgicrmopn\naaa\njchzalrnumimnmhp\nhaegwjzuvuyypxyu\ndvszwmarrgswjxmb\n";
        assert_eq!(nice_string_count(input), 2);
    }

    #[test]
    fn nice_v2_all_rules() {
        assert_eq!(nice_string_v2_count("qjhvhtzxzqqjkmpb"), 1);
    }

    #[test]
    fn nice_v2_overlapping_rules() {
        assert_eq!(nice_string_v2_count("xxyxx"), 1);
    }

    #[test]
    fn naughty_v2_no_letter_around_another() {
        assert!(!contains_letter_around_another("uurcxstgmygtbstg"));
    }

    #[test]
    fn naughty_v2_no_pair_twice() {
        assert!(!contains_pair_of_letters_twice("ieodomkazucvgmuy"));
    }

    #[test]
    fn pair_twice_overlapping_rejected() {
        assert!(!contains_pair_of_letters_twice("aaa"));
    }

    #[test]
    fn pair_twice_same_letter_run_not_overlapping() {
        assert!(contains_pair_of_letters_twice("aaaa"));
    }

    #[test]
    fn nice_string_v2_count_examples() {
        let input = "qjhvhtzxzqqjkmpb\nxxyxx\nuurcxstgmygtbstg\nieodomkazucvgmuy\n";
        assert_eq!(nice_string_v2_count(input), 2);
    }

    #[test]
    fn three_vowels_examples() {
        assert!(has_3_vowels("aei"));
        assert!(has_3_vowels("xazegov"));
        assert!(has_3_vowels("aeiouaeiouaeiou"));
    }

    #[test]
    fn letter_twice_in_a_row_examples() {
        assert!(contains_letter_twice_in_a_row("xx"));
        assert!(contains_letter_twice_in_a_row("abcdde"));
        assert!(contains_letter_twice_in_a_row("aabbccdd"));
    }

    #[test]
    fn pair_twice_examples() {
        assert!(contains_pair_of_letters_twice("xyxy"));
        assert!(contains_pair_of_letters_twice("aabcdefgaa"));
        assert!(!contains_pair_of_letters_twice("aaa"));
    }

    #[test]
    fn letter_around_another_examples() {
        assert!(contains_letter_around_another("xyx"));
        assert!(contains_letter_around_another("abcdefeghi"));
        assert!(contains_letter_around_another("aaa"));
    }
}
