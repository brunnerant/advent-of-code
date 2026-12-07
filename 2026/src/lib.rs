use std::{marker::PhantomData, str::FromStr};

pub mod days;
pub mod grid;
pub mod dag;

pub trait Problem<Out1 = usize, Out2 = usize> {
    fn part1(&self) -> Out1;
    fn part2(&self) -> Out2;
}

struct ProblemStr<Out1, Out2, P: Problem<Out1, Out2>> {
    problem: P,
    _out1: PhantomData<Out1>,
    _out2: PhantomData<Out2>,
}

impl<Out1, Out2, P: Problem<Out1, Out2>> ProblemStr<Out1, Out2, P> {
    pub fn new(problem: P) -> Self {
        Self {
            problem,
            _out1: PhantomData,
            _out2: PhantomData,
        }
    }
}

impl<Out1: ToString, Out2: ToString, P: Problem<Out1, Out2>> Problem<String, String>
    for ProblemStr<Out1, Out2, P>
{
    fn part1(&self) -> String {
        self.problem.part1().to_string()
    }

    fn part2(&self) -> String {
        self.problem.part2().to_string()
    }
}

pub trait Parser {
    fn parse(&self, input: &str) -> Result<Box<dyn Problem<String, String>>, String>;
}

struct SimpleParser<P: Problem<Out1, Out2>, Out1 = usize, Out2 = usize> {
    _problem: PhantomData<P>,
    _out1: PhantomData<Out1>,
    _out2: PhantomData<Out2>,
}

impl<Out1: 'static, Out2: 'static, P: Problem<Out1, Out2> + 'static> Parser
    for SimpleParser<P, Out1, Out2>
where
    P: FromStr<Err = String>,
    Out1: ToString,
    Out2: ToString,
{
    fn parse(&self, input: &str) -> Result<Box<dyn Problem<String, String>>, String> {
        let problem = P::from_str(input)?;
        Ok(Box::new(ProblemStr::new(problem)))
    }
}

impl<Out1, Out2, P: Problem<Out1, Out2>> SimpleParser<P, Out1, Out2> {
    fn boxed() -> Box<dyn Parser>
    where
        Self: Parser + 'static,
    {
        Box::new(Self {
            _problem: PhantomData,
            _out1: PhantomData,
            _out2: PhantomData,
        })
    }
}

pub fn day(day: usize) -> Result<Box<dyn Parser>, String> {
    match day {
        1 => Ok(SimpleParser::<days::day01::Day01>::boxed()),
        2 => Ok(SimpleParser::<days::day02::Day02>::boxed()),
        3 => Ok(SimpleParser::<days::day03::Day03>::boxed()),
        4 => Ok(SimpleParser::<days::day04::Day04>::boxed()),
        5 => Ok(SimpleParser::<days::day05::Day05>::boxed()),
        6 => Ok(SimpleParser::<days::day06::Day06, usize, days::day06::Pair>::boxed()),
        _ => Err(format!("Day {day} is not implemented")),
    }
}
