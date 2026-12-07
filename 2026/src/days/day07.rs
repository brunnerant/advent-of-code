use std::{
    collections::HashMap,
    str::{FromStr, SplitAsciiWhitespace},
};

use itertools::Itertools;

use crate::{Pair, Problem, dag::Dag};

pub struct Day07 {
    pub positions: Vec<Position<usize>>,
    pub name_to_idx: HashMap<String, usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Position<Id> {
    Unknown,
    At { x: isize, y: isize },
    OffsetFrom { from: Id, dx: isize, dy: isize },
    Between { a: Id, b: Id },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instruction<Id> {
    pub node: Id,
    pub position: Position<Id>,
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

    pub fn parse(line: &'a str) -> Result<Instruction<&'a str>, String> {
        Self::from_line(line).parse_instruction()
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

    pub fn parse_instruction(&mut self) -> Result<Instruction<&'a str>, String> {
        let node = self.next()?;
        self.expect_next("is")?;
        let tk = self.next()?;
        let position = match tk {
            "at" => {
                let (x, y) = self.expect_coord()?;
                Position::At { x, y }
            }
            "between" => {
                let a = self.next()?;
                self.expect_next("and")?;
                let b = self.next()?;
                Position::Between { a, b }
            }
            _ => {
                let (dx, dy) = Self::parse_coord(tk)?;
                self.expect_next("from")?;
                let from = self.next()?;
                Position::OffsetFrom { from, dx, dy }
            }
        };
        self.expect_end()?;
        Ok(Instruction { node, position })
    }
}

impl FromStr for Day07 {
    type Err = String;

    fn from_str<'a>(input: &'a str) -> Result<Self, Self::Err> {
        let mut instructions = vec![];
        for line in input.lines() {
            instructions.push(Parser::parse(line)?);
        }
        let mut name_to_idx: HashMap<String, _> = HashMap::new();
        let mut idx = |name: &'a str| {
            let next_idx = name_to_idx.len();
            *name_to_idx.entry(name.to_string()).or_insert(next_idx)
        };

        let instructions: Vec<_> = instructions
            .into_iter()
            .map(|i| Instruction {
                node: idx(i.node),
                position: match i.position {
                    Position::At { x, y } => Position::At { x, y },
                    Position::OffsetFrom { from, dx, dy } => Position::OffsetFrom {
                        from: idx(from),
                        dx,
                        dy,
                    },
                    Position::Between { a, b } => Position::Between {
                        a: idx(a),
                        b: idx(b),
                    },
                    Position::Unknown => Position::Unknown,
                },
            })
            .collect();

        let mut positions = vec![Position::Unknown; name_to_idx.len()];
        for i in instructions {
            positions[i.node] = i.position;
        }

        Ok(Self {
            positions,
            name_to_idx,
        })
    }
}

impl Day07 {
    pub fn positions(&self) -> Vec<Option<Pair>> {
        let mut dag = Dag::from_nodes(vec![None; self.positions.len()]);
        for (idx, pos) in self.positions.iter().enumerate() {
            match pos {
                Position::OffsetFrom { from, .. } => {
                    dag.add_edge(*from, idx);
                }
                Position::Between { a, b } => {
                    dag.add_edge(*a, idx);
                    dag.add_edge(*b, idx);
                }
                _ => {}
            }
        }
        for node in dag.topological_sort().unwrap() {
            match self.positions[node] {
                Position::At { x, y } => dag[node] = Some(Pair(x, y)),
                Position::OffsetFrom { from, dx, dy } => {
                    dag[node] = dag[from].map(|p| p + Pair(dx, dy))
                }
                Position::Between { a, b } => {
                    dag[node] = dag[a]
                        .and_then(|a| dag[b].map(|b| (a, b)))
                        .map(|(a, b)| (a + b) / 2)
                }
                Position::Unknown => {}
            }
        }
        dag.into_nodes()
    }
}

impl Problem<Pair, Pair> for Day07 {
    fn part1(&self) -> Pair {
        let positions = self.positions();
        positions[self.name_to_idx["SHOVEL"]].unwrap()
    }

    fn part2(&self) -> Pair {
        let positions = self.positions();
        positions[self.name_to_idx["X"]].unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::Day07;
    use crate::{
        Pair, Problem,
        days::day07::{Instruction, Parser, Position},
    };

    fn part1(input: &str) -> Pair {
        input.parse::<Day07>().unwrap().part1()
    }

    #[test]
    fn test_parse() {
        assert_eq!(
            Parser::parse("A is at 0,0"),
            Ok(Instruction {
                node: "A",
                position: Position::At { x: 0, y: 0 }
            })
        );
        assert_eq!(
            Parser::parse("A is +1,-1 from B"),
            Ok(Instruction {
                node: "A",
                position: Position::OffsetFrom {
                    from: "B",
                    dx: 1,
                    dy: -1
                }
            })
        );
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
