use aoc::common;
use itertools::Itertools;

const CODE: &str = "roygbv";

fn compute(input: &str) -> usize {
    let input = input.trim();
    let chars: Vec<char> = input.chars().collect();
    let mut found = None;
    for l in 1..input.len() {
        found = Some(l);
        for c in CODE.chars() {
            let indices: Vec<usize> = input.match_indices(c).map(|i| i.0).collect();

            for (other_idx, other) in chars.iter().enumerate() {
                if *other == c || *other == '?' {
                    continue;
                }
                for my_idx in indices.iter() {
                    if ((*my_idx as i64 - other_idx as i64).unsigned_abs() as usize)
                        .is_multiple_of(l)
                    {
                        found = None;
                        break;
                    }
                }
                if found.is_none() {
                    break;
                }
            }

            if found.is_none() {
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }

    if let Some(x) = found {
        x
    } else {
        input.len()
    }
}

fn solve<const PART: usize>(input_lines: &str) -> usize {
    let mut ans = 0;
    if PART == 1 {
        for input in input_lines.split("\n") {
            ans += compute(input.trim());
        }
    } else {
        let input = input_lines.split("\n").map(|line| line.trim()).join("");
        ans = compute(&input);
    }

    ans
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
        let sample_input = "
            rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???";
        assert_eq!(solve::<1>(sample_input), 16);
    }

    #[test]
    fn test_samples_part2() {
        let sample_input = "rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r";
        assert_eq!(solve::<2>(sample_input), 16);
    }
}
