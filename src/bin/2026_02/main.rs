use aoc::common;
use itertools::Itertools;

const PATH: &str = "roygbv";
const SORT_INDEX: &str = "rvbgyo";
fn solve<const PART: usize>(input: &str) -> usize {
    let mut total = 0;
    let input = if PART == 2 {
        input
            .trim()
            .chars()
            .sorted_by(|a, b| {
                let i = SORT_INDEX.find(*a);
                let j = SORT_INDEX.find(*b);
                i.cmp(&j)
            })
            .collect::<String>()
    } else {
        input.trim().to_string()
    };

    let mut last = 0;
    for p in input.chars() {
        let x = PATH.find(p).unwrap() as i32;
        let steps = if x == last { 6 } else { (x - last + 6) % 6 };
        total += steps;
        last = x;
    }
    total as usize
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
    fn test_samples_part1() {
        let sample_input1 = "obbvb";
        let sample_input2 = "roygbv";
        let sample_input3 = "vbgyor";
        let sample_input4 = "vvvvvv";
        assert_eq!(solve::<1>(sample_input1), 16);
        assert_eq!(solve::<1>(sample_input2), 11);
        assert_eq!(solve::<1>(sample_input3), 30);
        assert_eq!(solve::<1>(sample_input4), 35);
    }

    #[test]
    fn test_samples_part2() {
        let sample_input5 = "rybryb";
        let sample_input6 = "vrvbvg";
        let sample_input7 = "groovyyoyo";
        let sample_input8 = "roygbvroygbvroygbv";
        assert_eq!(solve::<2>(sample_input5), 32);
        assert_eq!(solve::<2>(sample_input6), 33);
        assert_eq!(solve::<2>(sample_input7), 55);
        assert_eq!(solve::<2>(sample_input8), 103);
    }
}
