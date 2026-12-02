use aoc2026::{Day, run};
use itertools::Itertools;
use std::{num::ParseIntError, str::FromStr};
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error(transparent)]
    ParseError(#[from] ParseIntError),
}

struct Input(Vec<u32>);

impl FromStr for Input {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.lines().map(str::parse).try_collect()?))
    }
}

struct Solution;

impl Solution {
    fn ids_by_frequency(input: &Input) -> impl DoubleEndedIterator<Item = u32> {
        input
            .0
            .iter()
            .counts()
            .into_iter()
            .sorted_by_key(|(_, v)| *v)
            .map(|(k, _)| *k)
    }
}

impl Day for Solution {
    type Input = Input;
    type Answer1 = u32;
    type Answer2 = u32;

    fn part1(input: &Self::Input) -> Self::Answer1 {
        Self::ids_by_frequency(input).rev().take(3).product()
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        Self::ids_by_frequency(input).take(3).product()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run::<Solution>()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_input() -> Result<Input, Error> {
        r"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"
        .trim_start_matches('\n')
        .parse()
    }

    #[test]
    fn part1() -> Result<(), Error> {
        assert_eq!(Solution::part1(&example_input()?), 186276);
        Ok(())
    }

    #[test]
    fn part2() -> Result<(), Error> {
        assert_eq!(Solution::part2(&example_input()?), 193050);
        Ok(())
    }
}
