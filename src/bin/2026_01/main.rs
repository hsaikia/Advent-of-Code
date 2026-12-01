use std::collections::HashMap;

use aoc::{common, io};

fn solve<const PART: usize>(input: &str) -> usize {
    let mut map: HashMap<usize, usize> = HashMap::new();
    let numbers: Vec<usize> = input.lines().map(|x| io::parse_num(x)).collect();
    for n in numbers {
        map.entry(n).and_modify(|v| *v += 1).or_insert(1);
    }
    let mut pairs: Vec<(usize, usize)> = map.into_iter().map(|(k, v)| (k, v)).collect();
    if PART == 1 {
        pairs.sort_by(|a, b| b.1.cmp(&a.1));
    } else {
        pairs.sort_by(|a, b| a.1.cmp(&b.1));
    }

    pairs[0].0 * pairs[1].0 * pairs[2].0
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
        let sample_input =
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";
        assert_eq!(solve::<1>(sample_input), 186276);
        assert_eq!(solve::<2>(sample_input), 193050);
    }
}
