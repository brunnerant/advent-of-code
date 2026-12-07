macro_rules! bench_day {
    ($day_name:ident, $day_problem:ident) => {
        mod $day_name {
            use aoc2026::{Problem, days::$day_name::$day_problem};

            const INPUT: &str = include_str!(concat!("../inputs/", stringify!($day_name), ".txt"));

            #[divan::bench]
            fn parse() {
                let _ = INPUT.parse::<$day_problem>().unwrap();
            }

            #[divan::bench]
            fn part1(bencher: divan::Bencher) {
                bencher
                    .with_inputs(|| INPUT.parse::<$day_problem>().unwrap())
                    .bench_refs(|day| day.part1());
            }

            #[divan::bench]
            fn part2(bencher: divan::Bencher) {
                bencher
                    .with_inputs(|| INPUT.parse::<$day_problem>().unwrap())
                    .bench_refs(|day| day.part2());
            }
        }
    };
}

bench_day!(day01, Day01);
bench_day!(day02, Day02);
bench_day!(day03, Day03);
bench_day!(day04, Day04);
bench_day!(day05, Day05);
bench_day!(day06, Day06);
bench_day!(day07, Day07);

fn main() {
    divan::main();
}
