use std::str::FromStr;

use crate::Problem;

pub struct Day02 {
    colors: Vec<u8>,
}

impl FromStr for Day02 {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let colors = input
            .trim()
            .chars()
            .map(|c| match c {
                'r' => Ok(0),
                'o' => Ok(1),
                'y' => Ok(2),
                'g' => Ok(3),
                'b' => Ok(4),
                'v' => Ok(5),
                _ => Err(format!("Invalid character: {c}")),
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { colors })
    }
}

impl Problem for Day02 {
    fn part1(&self) -> usize {
        let mut pos = 0;
        let mut count = 0;
        for &color in &self.colors {
            count += if color > pos {
                color - pos
            } else {
                color + 6 - pos
            } as usize;
            pos = color;
        }
        count
    }

    fn part2(&self) -> usize {
        let mut counts = [0; 6];
        for &color in &self.colors {
            counts[color as usize] += 1;
        }
        let mut pos = 6;
        let mut count = 0;
        for i in (1..=6).rev() {
            if counts[i % 6] == 0 {
                continue;
            }
            count += i + 6 - pos;
            count += (counts[i % 6] - 1) * 6;
            pos = i;
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::Day02;
    use crate::Problem;

    fn part1(input: &str) -> usize {
        input.parse::<Day02>().unwrap().part1()
    }

    fn part2(input: &str) -> usize {
        input.parse::<Day02>().unwrap().part2()
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
