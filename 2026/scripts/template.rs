use std::str::FromStr;

use crate::Problem;

pub struct DayXY {}

impl FromStr for DayXY {
    type Err = String;

    fn from_str(_input: &str) -> Result<Self, Self::Err> {
        Ok(Self {})
    }
}

impl Problem for DayXY {
    fn part1(&self) -> usize {
        0
    }

    fn part2(&self) -> usize {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::DayXY;
    use crate::Problem;

    fn part1(input: &str) -> usize {
        input.parse::<DayXY>().unwrap().part1()
    }

    fn part2(input: &str) -> usize {
        input.parse::<DayXY>().unwrap().part2()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(""), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(""), 0);
    }
}
