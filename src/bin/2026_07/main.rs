use std::collections::HashMap;

use aoc::{
    common, io,
    lin_solver::{Equation, Solver},
};

fn solve<const PART: usize>(input: &str) -> (f64, f64) {
    let mut solver_x = Solver::<f64>::new();
    let mut solver_y = Solver::<f64>::new();
    for line in input.lines() {
        if line.contains("at") {
            let tokens = io::tokenize(line, " is at ");
            let coords = io::tokenize_nums(tokens[1], ",");

            let mut coefficients = HashMap::new();
            coefficients.insert(tokens[0].to_string(), 1.0);
            let eq_x = Equation::new(&coefficients, coords[0]);
            let eq_y = Equation::new(&coefficients, coords[1]);
            solver_x.add_equation(eq_x);
            solver_y.add_equation(eq_y);
        }
        if line.contains("from") {
            let tokens = io::tokenize(line, " from ");
            let parts = io::tokenize(tokens[0], " is ");
            let coords = io::tokenize_nums(parts[1], ",");

            let mut coefficients = HashMap::new();
            coefficients.insert(parts[0].to_string(), 1.0);
            coefficients.insert(tokens[1].to_string(), -1.0);
            let eq_x = Equation::new(&coefficients, coords[0]);
            let eq_y = Equation::new(&coefficients, coords[1]);
            solver_x.add_equation(eq_x);
            solver_y.add_equation(eq_y);
        }
        if line.contains("between") {
            let tokens = io::tokenize(line, " is between ");
            let parts = io::tokenize(tokens[1], " and ");

            let mut coefficients = HashMap::new();
            coefficients.insert(parts[0].to_string(), 1.0);
            coefficients.insert(parts[1].to_string(), 1.0);
            coefficients.insert(tokens[0].to_string(), -2.0);
            let eq_x = Equation::new(&coefficients, 0.);
            let eq_y = Equation::new(&coefficients, 0.);
            solver_x.add_equation(eq_x);
            solver_y.add_equation(eq_y);
        }
    }
    let answer_x = solver_x.solve();
    let answer_y = solver_y.solve();

    if PART == 1 {
        (
            *answer_x.get("SHOVEL").unwrap(),
            *answer_y.get("SHOVEL").unwrap(),
        )
    } else {
        (*answer_x.get("X").unwrap(), *answer_y.get("X").unwrap())
    }
}

fn main() {
    if let Some(input) = common::get_input() {
        common::timed(&input, solve::<1>, true);
        common::timed(&input, solve::<2>, false);
    }
}

#[cfg(test)]
mod tests {
    use aoc::analytic::assert_close;

    use super::*;

    #[test]
    fn test_samples() {
        let sample_input = "A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B";
        let sol = solve::<1>(sample_input);
        assert_close(sol.0, 10185.0);
        assert_close(sol.1, 13797.0);
    }
}
