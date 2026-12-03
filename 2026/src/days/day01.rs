use std::collections::HashMap;
use std::str::FromStr;

use itertools::Itertools;

use crate::Problem;

pub struct Day01 {
    nums: Vec<usize>,
}

impl FromStr for Day01 {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let nums = input
            .lines()
            .enumerate()
            .map(|(i, line)| {
                line.parse::<usize>()
                    .map_err(|e| format!("line {}: {e}", i + 1))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { nums })
    }
}

impl Day01 {
    fn counts(&self) -> HashMap<usize, usize> {
        let mut counts = HashMap::<usize, usize>::with_capacity(self.nums.len());
        for &num in &self.nums {
            *counts.entry(num).or_insert(0) += 1;
        }
        counts
    }
}

impl Problem for Day01 {
    fn part1(&self) -> usize {
        self.counts()
            .into_iter()
            .sorted_by_key(|&(_, count)| std::cmp::Reverse(count))
            .take(3)
            .map(|(key, _)| key)
            .product::<usize>()
    }

    fn part2(&self) -> usize {
        self.counts()
            .into_iter()
            .sorted_by_key(|&(_, count)| count)
            .take(3)
            .map(|(key, _)| key)
            .product::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::Day01;
    use crate::Problem;

    const TEST_INPUT: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    fn part1(input: &str) -> usize {
        input.parse::<Day01>().unwrap().part1()
    }

    fn part2(input: &str) -> usize {
        input.parse::<Day01>().unwrap().part2()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(TEST_INPUT), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(TEST_INPUT), 193050);
    }
}
