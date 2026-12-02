use std::process::ExitCode;

const USAGE: &str = "Usage: cargo run -- [d<day>[p<part>]] [input file]
  (no args)        run every implemented day
  d1               run both parts of day 1
  d1p2             run only part 2 of day 1
  d1 path/to/file  run day 1 on another input file";

struct Filter {
    day: usize,
    part: Option<usize>,
}

fn parse_filter(arg: &str) -> Result<Filter, String> {
    let invalid = || format!("Invalid filter: {arg:?}\n{USAGE}");
    let rest = arg.strip_prefix('d').ok_or_else(invalid)?;
    let (day, part) = match rest.split_once('p') {
        Some((day, part)) => (day, Some(part)),
        None => (rest, None),
    };
    let day = day.parse().map_err(|_| invalid())?;
    let part = match part {
        None => None,
        Some("1") => Some(1),
        Some("2") => Some(2),
        Some(_) => return Err(invalid()),
    };
    Ok(Filter { day, part })
}

fn run_day(day: usize, part: Option<usize>, path: Option<&str>) -> Result<(), String> {
    let parser = aoc2026::day(day)?;
    let default_path = format!("inputs/day{day:02}.txt");
    let path = path.unwrap_or(&default_path);
    let input = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let problem = parser
        .parse(&input)
        .map_err(|e| format!("Day {day}: failed to parse {path}: {e}"))?;
    if part != Some(2) {
        println!("Day {day} - Part 1: {}", problem.part1());
    }
    if part != Some(1) {
        println!("Day {day} - Part 2: {}", problem.part2());
    }
    Ok(())
}

fn run(args: &[String]) -> Result<(), String> {
    match args {
        [] => {
            for day in (1..=25).filter(|&d| aoc2026::day(d).is_ok()) {
                run_day(day, None, None)?;
            }
            Ok(())
        }
        [filter] => {
            let f = parse_filter(filter)?;
            run_day(f.day, f.part, None)
        }
        [filter, path] => {
            let f = parse_filter(filter)?;
            run_day(f.day, f.part, Some(path))
        }
        _ => Err(USAGE.to_string()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
