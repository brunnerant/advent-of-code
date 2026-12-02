use aoc2026::Problem;

pub struct Day02;

impl Problem for Day02 {
    type Input = Vec<u8>;
    const INPUT: &str = include_str!("../../inputs/day02.txt");
    const DAY: usize = 2;

    fn parse(input: &str) -> Self::Input {
        input
            .trim()
            .chars()
            .map(|c| match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!("Invalid character: {}", c),
            })
            .collect()
    }

    fn part1(input: &Self::Input) -> usize {
        let mut pos = 0;
        let mut count = 0;
        for &color in input {
            count += if color > pos {
                color - pos
            } else {
                color + 6 - pos
            } as usize;
            pos = color;
        }
        count
    }

    fn part2(input: &Self::Input) -> usize {
        let mut counts = [0; 6];
        for &color in input {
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

fn main() {
    Day02::run();
}

#[cfg(test)]
mod tests {
    use super::Day02;
    use aoc2026::Problem;

    #[test]
    fn test_part1() {
        assert_eq!(Day02::part1_on_str("obbvb"), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(Day02::part2_on_str("rybryb"), 32);
        assert_eq!(Day02::part2_on_str("groovyyoyo"), 55);
        assert_eq!(Day02::part2_on_str("roygbvroygbvroygbv"), 103);
    }
}
