use aoc2026::{Day, run};
use itertools::Itertools;
use std::{iter, str::FromStr};
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {}

struct Input(Vec<char>);

impl FromStr for Input {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.trim().chars().collect()))
    }
}

struct Solution;

impl Solution {
    fn distance(src: char, dst: char) -> u32 {
        let pos = |c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        };
        let (src, dst) = (pos(src), pos(dst));
        dst + if src >= dst { 6 } else { 0 } - src
    }
}

impl Day for Solution {
    type Input = Input;
    type Answer1 = u32;
    type Answer2 = u32;

    fn part1(input: &Self::Input) -> Self::Answer1 {
        iter::once(&'r')
            .chain(input.0.iter())
            .tuple_windows()
            .map(|(&a, &b)| Self::distance(a, b))
            .sum()
    }

    fn part2(_input: &Self::Input) -> Self::Answer2 {
        todo!()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run::<Solution>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() -> Result<(), Error> {
        assert_eq!(Solution::part1(&"obbvb".parse()?), 16);
        assert_eq!(Solution::part1(&"roygbv".parse()?), 11);
        assert_eq!(Solution::part1(&"vbgyor".parse()?), 30);
        assert_eq!(Solution::part1(&"vvvvvv".parse()?), 35);
        Ok(())
    }
}
