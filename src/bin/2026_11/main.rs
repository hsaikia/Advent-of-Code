use aoc::{
    common, io,
    range::{Range, RangeUnion},
};

#[derive(Clone)]
enum Conditional {
    Lesser(i64),
    Greater(i64),
}

enum ReverseTransform {
    ReverseAdd(i64),
    ReverseSubtractFrom(i64),
}

fn apply_reverse_transform(range_union: &RangeUnion<i64>, tr: ReverseTransform) -> RangeUnion<i64> {
    let mut ret = RangeUnion::<i64>::new();
    match tr {
        ReverseTransform::ReverseAdd(x) => {
            for r in &range_union.ranges {
                ret.add_range(Range::new(r.a - x, r.b - x));
            }
        }
        ReverseTransform::ReverseSubtractFrom(x) => {
            for r in &range_union.ranges {
                ret.add_range(Range::new(x - r.b + 1, x - r.a + 1));
            }
        }
    }
    ret
}

fn apply_conditional(range_union: &mut RangeUnion<i64>, cond: Conditional) {
    match cond {
        Conditional::Greater(x) => {
            for r in range_union.ranges.iter_mut() {
                if r.contains(x) {
                    r.a = x + 1;
                }
            }
            range_union.ranges.retain(|r| r.a > x);
        }
        Conditional::Lesser(x) => {
            for r in range_union.ranges.iter_mut() {
                if r.contains(x) {
                    r.b = x;
                }
            }
            range_union.ranges.retain(|r| r.b <= x);
        }
    }
}

fn apply_inverse_conditional(range_union: &mut RangeUnion<i64>, cond: Conditional) {
    match cond {
        Conditional::Greater(x) => {
            for r in range_union.ranges.iter_mut() {
                if r.contains(x) {
                    r.b = x + 1;
                }
            }
            range_union.ranges.retain(|r| r.b <= x + 1);
        }
        Conditional::Lesser(x) => {
            for r in range_union.ranges.iter_mut() {
                if r.contains(x) {
                    r.a = x;
                }
            }
            range_union.ranges.retain(|r| r.a >= x);
        }
    }
}

fn solve_part2(input: &str) -> usize {
    let mut acc: RangeUnion<i64> = RangeUnion {
        ranges: vec![Range::new(2026, 2027)],
    };
    for line in input.rsplit("\n") {
        if line.is_empty() {
            continue;
        }

        let rhs = io::tokenize(line, " = ")[1];
        let (opt_conditional, reverse_transform) = if rhs.contains("if") {
            let tokens = io::tokenize(rhs, " if ");
            let stmt = tokens[0];
            let cond = tokens[1];
            let conditional = if cond.contains("<") {
                let lg: i64 = io::parse_num(io::tokenize(cond, " < ")[1]);
                Conditional::Lesser(lg)
            } else {
                let lg: i64 = io::parse_num(io::tokenize(cond, " > ")[1]);
                Conditional::Greater(lg)
            };
            let rev_tr = if stmt.contains("+") {
                let x: i64 = io::parse_num(io::tokenize(stmt, " + ")[1]);
                ReverseTransform::ReverseAdd(x)
            } else {
                let x: i64 = io::parse_num(io::tokenize(stmt, " - ")[0]);
                ReverseTransform::ReverseSubtractFrom(x)
            };
            (Some(conditional), rev_tr)
        } else {
            let rev_tr = if rhs.contains("+") {
                let x: i64 = io::parse_num(io::tokenize(rhs, " + ")[1]);
                ReverseTransform::ReverseAdd(x)
            } else {
                let x: i64 = io::parse_num(io::tokenize(rhs, " - ")[0]);
                ReverseTransform::ReverseSubtractFrom(x)
            };
            (None, rev_tr)
        };
        let mut new_acc = apply_reverse_transform(&acc, reverse_transform);
        if let Some(cond) = opt_conditional {
            // Conditional should be applied to all resulting ranges of the reverse transform
            apply_conditional(&mut new_acc, cond.clone());
            // Ranges outside of the conditional should be kept as is
            apply_inverse_conditional(&mut acc, cond);
            for r in acc.ranges {
                new_acc.add_range(r);
            }
        }
        acc = new_acc;
    }
    println!("{:?}", acc);
    acc.spread() as usize
}

fn solve_part1(input: &str) -> i64 {
    let mut acc: i64 = 2026;
    for line in input.split("\n") {
        if line.is_empty() {
            continue;
        }
        let rhs = io::tokenize(line, " = ")[1];
        if rhs.contains("if") {
            let tokens = io::tokenize(rhs, " if ");
            let stmt = tokens[0];
            let cond = tokens[1];
            if cond.contains("<") {
                let lg = io::parse_num(io::tokenize(cond, " < ")[1]);
                if acc < lg {
                    if stmt.contains("+") {
                        let x: i64 = io::parse_num(io::tokenize(stmt, " + ")[1]);
                        acc += x;
                    } else if stmt.contains("-") {
                        let x: i64 = io::parse_num(io::tokenize(stmt, " - ")[0]);
                        acc = x - acc;
                    }
                }
            } else if cond.contains(">") {
                let lg = io::parse_num(io::tokenize(cond, " > ")[1]);
                if acc > lg {
                    if stmt.contains("+") {
                        let x: i64 = io::parse_num(io::tokenize(stmt, " + ")[1]);
                        acc += x;
                    } else if stmt.contains("-") {
                        let x: i64 = io::parse_num(io::tokenize(stmt, " - ")[0]);
                        acc = x - acc;
                    }
                }
            }
        } else {
            if rhs.contains("+") {
                let x: i64 = io::parse_num(io::tokenize(rhs, " + ")[1]);
                acc += x;
            } else if rhs.contains("-") {
                let x: i64 = io::parse_num(io::tokenize(rhs, " - ")[0]);
                acc = x - acc;
            }
        }
    }
    acc
}

fn main() {
    if let Some(input) = common::get_input() {
        aoc::timed!(1, solve_part1, &input);
        aoc::timed!(2, solve_part2, &input);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        let sample_input = "
            acc = acc + 48 if acc < 460
            acc = 1538 - acc
            acc = 2109 - acc if acc > 1055
            acc = acc + 513
            acc = acc + -8 if acc > 1554
            acc = 3937 - acc
            acc = 4773 - acc if acc > 2385
            acc = acc + 1 if acc > 2380
            acc = 4765 - acc if acc < 2382
            acc = acc + -1 if acc < 2384
            acc = 4769 - acc if acc < 2385
            acc = acc + -359";
        assert_eq!(solve_part1(sample_input), 3545);
        assert_eq!(solve_part2(sample_input), 40);
    }
}
