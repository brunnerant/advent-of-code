use aoc2026::Problem;

pub struct DayXY;

impl Problem for DayXY {
    type Input = ();
    const INPUT: &str = include_str!("../../inputs/dayXY.txt");
    const DAY: usize = 0;

    fn parse(input: &str) -> Self::Input {
        return;
    }

    fn part1(input: &Self::Input) -> usize {
        0
    }

    fn part2(input: &Self::Input) -> usize {
        0
    }
}

fn main() {
    DayXY::run();
}

#[cfg(test)]
mod tests {
    use super::DayXY;
    use aoc2026::Problem;

    const TEST_INPUT: &str = "";

    #[test]
    fn test_part1() {
        assert_eq!(DayXY::part1_on_str(TEST_INPUT), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(DayXY::part2_on_str(TEST_INPUT), 0);
    }
}
