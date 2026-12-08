use aoc::{common, io};

fn find_seed_idx(seed_len: u64, idx: u64) -> u64 {
    if idx < seed_len {
        return idx;
    }

    let mut n = 1;

    while !(idx >= seed_len + n * (n - 1) / 2 && idx < seed_len + n * (n + 1) / 2) {
        n += 1;
    }

    let offset = idx - seed_len - n * (n - 1) / 2;
    let idx_prev = 2 * n - 1 - offset - 1;
    find_seed_idx(seed_len, idx_prev)
}

fn solve<const PART: usize>(input: &str) -> String {
    let lines: Vec<&str> = input.split("\n").collect();
    let seed: Vec<&str> = lines[0].trim().split(": ").collect();
    let idx_tokens: Vec<&str> = lines[1].trim().split(": ").collect();
    let idx: u64 = io::parse_num(idx_tokens[1]);
    let len_tokens: Vec<&str> = lines[2].trim().split(": ").collect();
    let len: u64 = io::parse_num(len_tokens[1]);

    let seed = seed[1].to_string();
    let idx = idx - 1;

    let idx = if PART == 2 {
        const LARGE: u64 = 100000000000000;
        LARGE + idx
    } else {
        idx
    };

    let mut ret = String::new();
    for i in idx..idx + len {
        let j = find_seed_idx(seed.len() as u64, i) as usize;
        ret.push_str(&seed[j..j + 1]);
    }

    ret
}

fn main() {
    if let Some(input) = common::get_input() {
        common::timed(&input, solve::<1>, true);
        common::timed(&input, solve::<2>, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        let sample_input = "Seed: abcde
            Password start: 60
            Password length: 8";
        assert_eq!(solve::<1>(sample_input), "dceacbed");
        assert_eq!(solve::<2>(sample_input), "edebcaac");
    }
}
