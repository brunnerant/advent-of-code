use std::{
    fmt::Display,
    iter::Sum,
    marker::PhantomData,
    ops::{Add, Div, Mul, Sub},
    str::FromStr,
};

pub mod days;
pub mod grid;
pub mod mat;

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

#[derive(PartialEq, Eq, Clone, Copy, Debug, Default)]
pub struct Pair(isize, isize);

impl Display for Pair {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

impl Add for Pair {
    type Output = Pair;
    fn add(self, rhs: Self) -> Self::Output {
        Pair(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub for Pair {
    type Output = Pair;
    fn sub(self, rhs: Self) -> Self::Output {
        Pair(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl Mul<isize> for Pair {
    type Output = Pair;
    fn mul(self, rhs: isize) -> Self::Output {
        Pair(self.0 * rhs, self.1 * rhs)
    }
}

impl Div<isize> for Pair {
    type Output = Pair;
    fn div(self, rhs: isize) -> Self::Output {
        Pair(self.0 / rhs, self.1 / rhs)
    }
}

impl Sum for Pair {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        let mut result = Pair::default();
        for pair in iter {
            result = result + pair;
        }
        result
    }
}

pub fn day(day: usize) -> Result<Box<dyn Parser>, String> {
    match day {
        1 => Ok(SimpleParser::<days::day01::Day01>::boxed()),
        2 => Ok(SimpleParser::<days::day02::Day02>::boxed()),
        3 => Ok(SimpleParser::<days::day03::Day03>::boxed()),
        4 => Ok(SimpleParser::<days::day04::Day04>::boxed()),
        5 => Ok(SimpleParser::<days::day05::Day05>::boxed()),
        6 => Ok(SimpleParser::<days::day06::Day06, usize, Pair>::boxed()),
        7 => Ok(SimpleParser::<days::day07::Day07, Pair, Pair>::boxed()),
        _ => Err(format!("Day {day} is not implemented")),
    }
}
