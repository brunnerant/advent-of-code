mod day03 {
    use aoc2026::{Problem, days::day03::Day03};

    const INPUT: &str = include_str!("../inputs/day03.txt");

    #[divan::bench]
    fn parse() {
        let _ = INPUT.parse::<Day03>().unwrap();
    }

    #[divan::bench]
    fn part1(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| INPUT.parse::<Day03>().unwrap())
            .bench_refs(|day03| day03.part1());
    }

    #[divan::bench]
    fn part2(bencher: divan::Bencher) {
        bencher
            .with_inputs(|| INPUT.parse::<Day03>().unwrap())
            .bench_refs(|day03| day03.part2());
    }
}

fn main() {
    divan::main();
}
