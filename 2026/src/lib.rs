use std::str::FromStr;

pub mod days;
pub mod grid;

pub trait Problem {
    fn part1(&self) -> usize;
    fn part2(&self) -> usize;
}

pub trait Parser {
    fn parse(&self, input: &str) -> Result<Box<dyn Problem>, String>;
}

struct SimpleParser<P: Problem> {
    _problem: std::marker::PhantomData<P>,
}

impl<P: Problem + 'static> Parser for SimpleParser<P>
where
    P: FromStr<Err = String>,
{
    fn parse(&self, input: &str) -> Result<Box<dyn Problem>, String> {
        let problem = P::from_str(input)?;
        Ok(Box::new(problem))
    }
}

impl<P: Problem> SimpleParser<P> {
    fn boxed() -> Box<dyn Parser>
    where
        Self: Parser + 'static,
    {
        Box::new(Self {
            _problem: std::marker::PhantomData,
        })
    }
}

pub fn day(day: usize) -> Result<Box<dyn Parser>, String> {
    match day {
        1 => Ok(SimpleParser::<days::day01::Day01>::boxed()),
        2 => Ok(SimpleParser::<days::day02::Day02>::boxed()),
        3 => Ok(SimpleParser::<days::day03::Day03>::boxed()),
        4 => Ok(SimpleParser::<days::day04::Day04>::boxed()),
        _ => Err(format!("Day {day} is not implemented")),
    }
}
