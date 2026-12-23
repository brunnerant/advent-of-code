use std::{
    collections::HashMap,
    str::{FromStr, SplitAsciiWhitespace},
};

use itertools::Itertools;

use crate::{Pair, Problem};

pub struct Day07 {
    pub equations: Vec<Equation<usize>>,
    pub name_to_idx: HashMap<String, usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Equation<Id> {
    pub lhs: Vec<(Id, isize)>, // sum over (i, c_i) of c_i * (x_i, y_i)
    pub rhs: Pair,             // equals (a, b)
}

struct Parser<'a, It: Iterator<Item = &'a str>> {
    tokens: It,
}

impl<'a> Parser<'a, SplitAsciiWhitespace<'a>> {
    pub fn from_line(line: &'a str) -> Self {
        Self {
            tokens: line.split_ascii_whitespace(),
        }
    }

    pub fn parse(line: &'a str) -> Result<Equation<&'a str>, String> {
        Self::from_line(line).parse_equation()
    }
}

impl<'a, It: Iterator<Item = &'a str>> Parser<'a, It> {
    pub fn next(&mut self) -> Result<&'a str, String> {
        self.tokens
            .next()
            .ok_or("unexpected end of input".to_string())
    }

    pub fn expect_next(&mut self, value: &str) -> Result<(), String> {
        let next = self.next()?;
        (next == value).ok_or(format!("expected '{value}' but got '{next}'"))
    }

    pub fn expect_end(&mut self) -> Result<(), String> {
        if let Some(next) = self.tokens.next() {
            Err(format!("expected end of input but got '{next}'"))
        } else {
            Ok(())
        }
    }

    pub fn expect_coord(&mut self) -> Result<(isize, isize), String> {
        Self::parse_coord(self.next()?)
    }

    fn parse_coord(input: &str) -> Result<(isize, isize), String> {
        let (x, y) = input
            .split(",")
            .map(Self::parse_number)
            .collect_tuple()
            .ok_or(format!("expected two components but got '{input}'"))?;
        Ok((x?, y?))
    }

    fn parse_number(input: &str) -> Result<isize, String> {
        input
            .parse()
            .map_err(|_| format!("invalid number '{input}'"))
    }

    pub fn parse_equation(&mut self) -> Result<Equation<&'a str>, String> {
        let node = self.next()?;
        self.expect_next("is")?;
        let tk = self.next()?;
        let equation = match tk {
            "at" => {
                let (x, y) = self.expect_coord()?;
                Equation {
                    lhs: vec![(node, 1)],
                    rhs: Pair(x, y),
                }
            }
            "between" => {
                let a = self.next()?;
                self.expect_next("and")?;
                let b = self.next()?;
                Equation {
                    lhs: vec![(node, 2), (a, -1), (b, -1)],
                    rhs: Pair(0, 0),
                }
            }
            _ => {
                let (dx, dy) = Self::parse_coord(tk)?;
                self.expect_next("from")?;
                let from = self.next()?;
                Equation {
                    lhs: vec![(node, 1), (from, -1)],
                    rhs: Pair(dx, dy),
                }
            }
        };
        self.expect_end()?;
        Ok(equation)
    }
}

impl FromStr for Day07 {
    type Err = String;

    fn from_str<'a>(input: &'a str) -> Result<Self, Self::Err> {
        let mut equations = vec![];
        for line in input.lines() {
            equations.push(Parser::parse(line)?);
        }
        let mut name_to_idx: HashMap<String, _> = HashMap::new();
        let mut idx = |name: &'a str| {
            let next_idx = name_to_idx.len();
            *name_to_idx.entry(name.to_string()).or_insert(next_idx)
        };

        let equations: Vec<_> = equations
            .into_iter()
            .map(|eq| Equation {
                lhs: eq
                    .lhs
                    .into_iter()
                    .map(|(name, coeff)| (idx(name), coeff))
                    .collect(),
                rhs: eq.rhs,
            })
            .collect();

        Ok(Self {
            equations,
            name_to_idx,
        })
    }
}

impl Equation<usize> {
    pub fn is_solved(&self, variables: &[Option<Pair>]) -> bool {
        self.lhs.iter().all(|&(idx, _)| variables[idx].is_some())
    }

    pub fn const_and_vars(
        &self,
        variables: &[Option<Pair>],
    ) -> (Pair, impl Iterator<Item = (usize, isize)>) {
        let lhs = self
            .lhs
            .iter()
            .filter_map(|&(idx, coeff)| variables[idx].map(|v| v * coeff))
            .sum::<Pair>();
        let vars = self
            .lhs
            .iter()
            .copied()
            .filter(|&(idx, _)| variables[idx].is_none());
        (self.rhs - lhs, vars)
    }

    pub fn solve(&self, variables: &mut [Option<Pair>]) -> Option<usize> {
        let (cst, vars) = self.const_and_vars(variables);
        if let Some((v_idx, coeff)) = vars.exactly_one().ok() {
            let v = cst / coeff;
            variables[v_idx].replace(v);
            Some(v_idx)
        } else {
            None
        }
    }
}

impl Day07 {
    pub fn known_variables(&self) -> Vec<Option<Pair>> {
        // Find the dependencies between variables and equations
        let mut dependencies = vec![Vec::new(); self.name_to_idx.len()];
        for (eq_idx, eq) in self.equations.iter().enumerate() {
            for &(v_idx, _) in &eq.lhs {
                dependencies[v_idx].push(eq_idx);
            }
        }

        // Solve equations as long as it is possible
        let mut variables = vec![None; self.name_to_idx.len()];
        let mut to_check = (0..self.equations.len()).collect_vec();
        while let Some(eq) = to_check.pop() {
            let Some(v) = self.equations[eq].solve(&mut variables) else {
                continue;
            };

            // Check the equations where this variable is present, if they're not already solved
            dependencies[v].retain(|&e| {
                if self.equations[e].is_solved(&variables) {
                    false
                } else {
                    to_check.push(e);
                    true
                }
            });
        }
        variables
    }

    /// Solve for the position of `target` with a mixed integer linear program.
    ///
    /// The system has fewer equations than unknowns, so this is a pure feasibility
    /// problem (zero objective). Only `target` is declared integer: the other unknowns
    /// may have no all-integer assignment ("between" constraints can force halves), and
    /// requiring one makes branch-and-bound run for minutes before reporting the model
    /// infeasible. The target is pinned down by the equations, so it takes the same
    /// value in every feasible solution.
    pub fn solve(&self, known_variables: &[Option<Pair>], target: usize) -> Pair {
        todo!()
    }
}

impl Problem<Pair, Pair> for Day07 {
    fn part1(&self) -> Pair {
        let positions = self.known_variables();
        positions[self.name_to_idx["SHOVEL"]].unwrap()
    }

    fn part2(&self) -> Pair {
        self.solve(&self.known_variables(), self.name_to_idx["X"])
    }
}

#[cfg(test)]
mod tests {
    use super::Day07;
    use crate::{Pair, Problem};

    fn part1(input: &str) -> Pair {
        input.parse::<Day07>().unwrap().part1()
    }

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(
                "A is at 10606,13707\n\
                B is +17,-161 from A\n\
                C is -91,+60 from D\n\
                E is at 10379,13888\n\
                G is +0,-0 from H\n\
                SHOVEL is between F and C\n\
                F is at 9960,13817\n\
                D is between E and B"
            ),
            Pair(10185, 13797)
        );
    }
}
