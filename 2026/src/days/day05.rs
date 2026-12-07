use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
    sync::LazyLock,
};

use itertools::Itertools;
use regex::RegexSet;

use crate::Problem;

#[derive(Clone, Copy, Debug)]
pub enum Operation {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Erase,
}

pub struct Day05 {
    pub buttons: Vec<Operation>,
}

static OP_REGEX: LazyLock<RegexSet> = LazyLock::new(|| {
    RegexSet::new([
        r"^\d+$",
        r"^\*\d+$",
        r"^/\d+$",
        r"^\d+->\d+$",
        r"^oct$",
        r"^bksp$",
    ])
    .unwrap()
});

impl FromStr for Operation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parse_u8 = |string: &str| string.parse::<u8>().map_err(|e| e.to_string());
        let op_idx = OP_REGEX
            .matches(s)
            .iter()
            .exactly_one()
            .map_err(|_| format!("invalid operation \"{s}\""))?;
        Ok(match op_idx {
            0 => Operation::Append(parse_u8(s)?),
            1 => Operation::Multiply(parse_u8(&s[1..])?),
            2 => Operation::Divide(parse_u8(&s[1..])?),
            3 => {
                let [a, b] = s.split("->").collect_array().unwrap();
                Operation::Replace(parse_u8(a)?, parse_u8(b)?)
            }
            4 => Operation::Octal,
            5 => Operation::Erase,
            _ => unreachable!(),
        })
    }
}

impl FromStr for Day05 {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut buttons = Vec::new();
        let mut chars = input.char_indices();
        loop {
            let start = match chars.find(|(_, c)| !c.is_ascii_whitespace()) {
                None => break, // end of input
                Some((_, c)) if c != '[' => {
                    return Err(format!("invalid character '{c}' outside braces"));
                }
                Some((idx, _)) => idx + 1,
            };
            let end = match chars.find(|&(_, c)| c == ']') {
                Some((idx, _)) => idx,
                _ => return Err("unclosed brace".to_string()),
            };
            buttons.push(input[start..end].parse()?);
        }
        Ok(Self { buttons })
    }
}

impl Operation {
    fn to_digits(mut n: usize, base: usize) -> Vec<usize> {
        let mut digits = Vec::with_capacity(10);
        while n > 0 {
            digits.push(n % base);
            n /= base;
        }
        if digits.is_empty() {
            digits.push(0);
        }
        digits
    }

    fn from_digits(digits: &[usize], base: usize) -> usize {
        let mut result = 0;
        for d in digits.iter().rev() {
            result = result * base + d;
        }
        result
    }

    pub fn apply(&self, n: usize) -> usize {
        match *self {
            Operation::Append(m) => 10 * n + m as usize,
            Operation::Multiply(m) => n * m as usize,
            Operation::Divide(m) => n / m as usize,
            Operation::Replace(i, j) => {
                let mut digits = Self::to_digits(n, 10);
                for d in digits.iter_mut() {
                    if *d == i as usize {
                        *d = j as usize;
                    }
                }
                Self::from_digits(&digits, 10)
            }
            Operation::Octal => {
                let digits = Self::to_digits(n, 8);
                Self::from_digits(&digits, 10)
            }
            Operation::Erase => n / 10,
        }
    }
}

impl Problem for Day05 {
    fn part1(&self) -> usize {
        let mut visited = HashSet::from([0]);
        let mut to_check = VecDeque::from([(0, 0)]);
        while let Some((d, n)) = to_check.pop_front() {
            if d >= 3 {
                continue;
            }
            for op in &self.buttons {
                let next = op.apply(n);
                if visited.insert(next) {
                    to_check.push_back((d + 1, next));
                }
            }
        }
        visited.iter().sum()
    }

    fn part2(&self) -> usize {
        let mut visited = HashSet::from([0]);
        let mut to_check = VecDeque::from([0]);
        while let Some(n) = to_check.pop_front() {
            for op in &self.buttons {
                let next = op.apply(n);
                if next < 10000 && visited.insert(next) {
                    to_check.push_back(next);
                }
            }
        }
        visited.iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::Day05;
    use crate::Problem;

    fn part1(input: &str) -> usize {
        input.parse::<Day05>().unwrap().part1()
    }

    fn part2(input: &str) -> usize {
        input.parse::<Day05>().unwrap().part2()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}
