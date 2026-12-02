
pub trait Problem {
    type Input;
    const INPUT: &'static str;
    const DAY: usize;

    fn parse(input: &str) -> Self::Input;
    fn part1(input: &Self::Input) -> usize;
    fn part2(input: &Self::Input) -> usize;

    fn part1_on_str(input: &str) -> usize {
        Self::part1(&Self::parse(input))
    }

    fn part2_on_str(input: &str) -> usize {
        Self::part2(&Self::parse(input))
    }

    fn run() {
        let input = Self::parse(Self::INPUT);
        println!("Day {} - Part 1: {}", Self::DAY, Self::part1(&input));
        println!("Day {} - Part 2: {}", Self::DAY, Self::part2(&input));
    }
}
