aoc::main!(decoded_literal_memory_diff, encoded_literal_memory_diff);

fn decoded_literal_memory_diff(input: &str) -> usize {
    input.lines().map(line_decode_subtraction).sum()
}

fn line_decode_subtraction(line: &str) -> usize {
    let line = line
        .strip_circumfix('"', '"')
        .expect("line should start and end with quotes");
    let mut chars = line.chars().peekable();
    let mut saved = 2; // stripped quotes
    while let Some((c, next)) = chars.next().zip(chars.peek().copied()) {
        match (c, next) {
            ('\\', '\\' | '"') => {
                saved += 1;
                chars.next();
            }
            ('\\', 'x') => {
                saved += 3;
                chars.nth(2);
            }
            ('\\', _) => panic!("unexpected escape sequence"),
            _ => {}
        }
    }
    saved
}

fn encoded_literal_memory_diff(input: &str) -> usize {
    input.lines().map(line_encoding_addition).sum()
}

fn line_encoding_addition(line: &str) -> usize {
    line.chars().filter(|c| matches!(c, '"' | '\\')).count() + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_memory_diff_examples() {
        let examples = [
            (r#""""#, 2),
            (r#""abc""#, 2),
            (r#""aaa\"aaa""#, 3),
            (r#""\x27""#, 5),
        ];
        for (line, expected) in examples {
            assert_eq!(decoded_literal_memory_diff(line), expected, "{line}");
        }
    }

    #[test]
    fn literal_memory_diff_total() {
        let input = r#"""
"abc"
"aaa\"aaa"
"\x27""#;
        assert_eq!(decoded_literal_memory_diff(input), 12);
    }

    #[test]
    fn encoded_literal_memory_diff_examples() {
        let examples = [
            (r#""""#, 4),
            (r#""abc""#, 4),
            (r#""aaa\"aaa""#, 6),
            (r#""\x27""#, 5),
        ];
        for (line, expected) in examples {
            assert_eq!(encoded_literal_memory_diff(line), expected, "{line}");
        }
    }

    #[test]
    fn encoded_literal_memory_diff_total() {
        let input = r#"""
"abc"
"aaa\"aaa"
"\x27""#;
        assert_eq!(encoded_literal_memory_diff(input), 19);
    }
}
