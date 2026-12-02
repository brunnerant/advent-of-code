use std::collections::HashMap;

use aoc2026::Problem;
use itertools::Itertools;

pub struct Day01;

impl Problem for Day01 {
    type Input = Vec<usize>;
    const INPUT: &str = include_str!("../../inputs/day01.txt");
    const DAY: usize = 1;

    fn parse(input: &str) -> Self::Input {
        input
            .lines()
            .map(|line| line.parse::<usize>().unwrap())
            .collect()
    }

    fn part1(input: &Self::Input) -> usize {
        let mut counts = HashMap::<usize, usize>::with_capacity(input.len());
        for &num in input {
            *counts.entry(num).or_insert(0) += 1;
        }
        counts
            .into_iter()
            .sorted_by_key(|&(_, count)| std::cmp::Reverse(count))
            .take(3)
            .map(|(key, _)| key)
            .product::<usize>()
    }

    fn part2(input: &Self::Input) -> usize {
        let mut counts = HashMap::<usize, usize>::with_capacity(input.len());
        for &num in input {
            *counts.entry(num).or_insert(0) += 1;
        }
        counts
            .into_iter()
            .sorted_by_key(|&(_, count)| count)
            .take(3)
            .map(|(key, _)| key)
            .product::<usize>()
    }
}

fn main() {
    Day01::run();
}

#[cfg(test)]
mod tests {
    use super::Day01;
    use aoc2026::Problem;

    const TEST_INPUT: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn test_part1() {
        assert_eq!(Day01::part1_on_str(TEST_INPUT), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(Day01::part2_on_str(TEST_INPUT), 193050);
    }
}
