use std::fmt::Write;
aoc::main!(lowest_suffix_5_zeroes, lowest_suffix_6_zeroes);

fn lowest_suffix_5_zeroes(input: &str) -> usize {
    let input = input.trim();
    find_lowest_suffix_hashing_into_hex_zeroes(input, 5)
}

fn lowest_suffix_6_zeroes(input: &str) -> usize {
    let input = input.trim();
    find_lowest_suffix_hashing_into_hex_zeroes(input, 6)
}

fn find_lowest_suffix_hashing_into_hex_zeroes(prefix: &str, zeroes: usize) -> usize {
    let bytes = zeroes / 2; // one hex is 4 bits
    let extra = zeroes % 2 == 1;

    let prefix_len = prefix.len();
    let mut to_hash = String::with_capacity(prefix_len + usize::MAX.ilog10() as usize + 1);
    to_hash.push_str(prefix);

    for i in 0.. {
        to_hash.truncate(prefix_len);
        write!(to_hash, "{i}").unwrap();

        let hash = md5::compute(to_hash.as_bytes());
        if hash[..bytes].iter().all(|&b| b == 0) && (!extra || hash[bytes] >> 4 == 0) {
            return i;
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowest_number_abcdef() {
        assert_eq!(lowest_suffix_5_zeroes("abcdef"), 609_043);
    }

    #[test]
    fn lowest_number_pqrstuv() {
        assert_eq!(lowest_suffix_5_zeroes("pqrstuv"), 1_048_970);
    }
}
