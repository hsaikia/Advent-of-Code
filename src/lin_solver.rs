use std::{
    collections::HashMap,
    fmt::Debug,
    ops::{Div, Mul, Sub},
};

use num::{One, Zero};

#[derive(Debug, Clone)]
pub struct Equation<T: Default> {
    coefficients: HashMap<String, T>,
    value: T,
}

impl<T: Clone + Default> Equation<T> {
    pub fn new(coefficients: &HashMap<String, T>, value: T) -> Self {
        Self {
            coefficients: coefficients.clone(),
            value,
        }
    }

    fn scale(&mut self, factor: T)
    where
        T: Mul<T, Output = T> + Copy,
    {
        for c in self.coefficients.values_mut() {
            *c = *c * factor;
        }
        self.value = self.value * factor;
    }

    fn subtract(&mut self, other: &Equation<T>)
    where
        T: Sub<T, Output = T> + Zero + PartialEq + From<f64> + PartialOrd,
    {
        for (key, val) in other.coefficients.iter() {
            self.coefficients
                .entry(key.to_string())
                .and_modify(|v| *v = v.clone() - val.clone())
                .or_insert(T::zero() - val.clone());
        }
        self.value = self.value.clone() - other.value.clone();
        self.coefficients
            .retain(|_, v| *v > T::from(1e-6) || *v < T::from(-1e-6));
    }
}

#[derive(Debug)]
pub struct Solver<T: Default + Clone + Debug> {
    equations: Vec<Equation<T>>,
    variables: Vec<String>,
}

impl<T: Default + Clone + Debug> Default for Solver<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Default + Clone + Debug> Solver<T> {
    pub fn new() -> Self {
        Self {
            equations: vec![],
            variables: vec![],
        }
    }

    pub fn add_equation(&mut self, eq: Equation<T>) {
        for var in eq.coefficients.keys() {
            if !self.variables.contains(var) {
                self.variables.push(var.clone());
            }
        }
        self.equations.push(eq);
    }

    pub fn solve(&mut self) -> HashMap<String, T>
    where
        T: Copy
            + One
            + Div<T, Output = T>
            + Sub<T, Output = T>
            + PartialEq
            + Zero
            + PartialOrd
            + From<f64>,
    {
        // Forward elimination
        let mut row = 0;
        self.variables.sort();
        for var in self.variables.iter() {
            let mut pivot = None;

            let mut best = T::zero();
            for i in row..self.equations.len() {
                if let Some(c) = self.equations[i].coefficients.get(var) {
                    if *c * *c > best * best {
                        best = if *c > T::zero() { *c } else { T::zero() - *c };
                        pivot = Some(i);
                    }
                }
            }
            let Some(p) = pivot else { continue };

            self.equations.swap(row, p);

            let c = self.equations[row].coefficients[var];
            self.equations[row].scale(T::one() / c);

            for i in (row + 1)..self.equations.len() {
                if let Some(fac) = self.equations[i].coefficients.get(var) {
                    if *fac > T::from(1e-6) || *fac < T::from(-1e-6) {
                        let mut tmp = self.equations[row].clone();
                        tmp.scale(*fac);
                        self.equations[i].subtract(&tmp);
                    }
                }
            }

            row += 1;
        }

        // Back-substitution
        let mut ans = HashMap::new();
        for i in (0..row).rev() {
            let unknowns: Vec<_> = self.equations[i]
                .coefficients
                .iter()
                .filter(|(v, c)| {
                    (**c > T::from(1e-6) || **c < T::from(-1e-6)) && !ans.contains_key(*v)
                })
                .map(|(v, _)| v.clone())
                .collect();
            if unknowns.len() == 1 {
                let var = unknowns[0].clone();
                if let Some(c) = self.equations[i].coefficients.get(&var) {
                    let mut rhs = self.equations[i].value;
                    for (v, cv) in &self.equations[i].coefficients {
                        if *v != var {
                            if let Some(kval) = ans.get(v) {
                                rhs = rhs - *cv * *kval;
                            }
                        }
                    }
                    ans.insert(var, rhs / *c);
                }
            }
        }

        ans
    }
}

#[cfg(test)]
mod tests {

    use crate::analytic::assert_close;

    use super::*;

    #[test]
    fn test1() {
        let mut solver = Solver::<f64>::new();

        let mut cf1 = HashMap::new();
        cf1.insert("X".to_string(), 2.0);
        cf1.insert("Y".to_string(), 1.0);
        let eq1 = Equation::new(&cf1, 5.0);
        solver.add_equation(eq1);

        let mut cf2 = HashMap::new();
        cf2.insert("X".to_string(), 1.0);
        cf2.insert("Y".to_string(), -1.0);
        let eq2 = Equation::new(&cf2, 1.0);
        solver.add_equation(eq2);

        let sol = solver.solve();
        if let Some(x) = sol.get("X") {
            assert_eq!(*x, 2.0);
        }
        if let Some(y) = sol.get("Y") {
            assert_eq!(*y, 1.0);
        }
    }

    #[test]
    fn test_multi_var() {
        let mut solver = Solver::<f64>::new();

        // 2X + 3Y - Z + W = 9
        let mut cf1 = HashMap::new();
        cf1.insert("X".to_string(), 2.0);
        cf1.insert("Y".to_string(), 3.0);
        cf1.insert("Z".to_string(), -1.0);
        cf1.insert("W".to_string(), 1.0);
        solver.add_equation(Equation::new(&cf1, 9.0));

        // X - Y + 2Z + W = 9
        let mut cf2 = HashMap::new();
        cf2.insert("X".to_string(), 1.0);
        cf2.insert("Y".to_string(), -1.0);
        cf2.insert("Z".to_string(), 2.0);
        cf2.insert("W".to_string(), 1.0);
        solver.add_equation(Equation::new(&cf2, 9.0));

        // -X + Y + Z - 2W = -4
        let mut cf3 = HashMap::new();
        cf3.insert("X".to_string(), -1.0);
        cf3.insert("Y".to_string(), 1.0);
        cf3.insert("Z".to_string(), 1.0);
        cf3.insert("W".to_string(), -2.0);
        solver.add_equation(Equation::new(&cf3, -4.0));

        // 3X + Y - Z + W = 6
        let mut cf4 = HashMap::new();
        cf4.insert("X".to_string(), 3.0);
        cf4.insert("Y".to_string(), 1.0);
        cf4.insert("Z".to_string(), -1.0);
        cf4.insert("W".to_string(), 1.0);
        solver.add_equation(Equation::new(&cf4, 6.0));

        let sol = solver.solve();
        assert_close(*sol.get("X").unwrap(), 1.0);
        assert_close(*sol.get("Y").unwrap(), 2.0);
        assert_close(*sol.get("Z").unwrap(), 3.0);
        assert_close(*sol.get("W").unwrap(), 4.0);
    }
}
