use aoc2026::{Day, run};
use itertools::Itertools;
use std::{cmp::Ordering, iter, str::FromStr};
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("invalid color")]
    InvalidColor,
}

#[derive(Clone, Copy)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Color {
    fn index(&self) -> u32 {
        match self {
            Self::R => 0,
            Self::O => 1,
            Self::Y => 2,
            Self::G => 3,
            Self::B => 4,
            Self::V => 5,
        }
    }
    fn distance((src, dst): (Self, Self)) -> u32 {
        let (src, dst) = (src.index(), dst.index());
        (if src >= dst { 6 } else { 0 }) + dst - src
    }
    fn furthest_compare(a: &Self, b: &Self) -> Ordering {
        ((6 - a.index()) % 6).cmp(&((6 - b.index()) % 6))
    }
}

struct Input(Vec<Color>);

impl FromStr for Input {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.trim()
                .chars()
                .map(|c| match c {
                    'r' => Ok(Color::R),
                    'o' => Ok(Color::O),
                    'y' => Ok(Color::Y),
                    'g' => Ok(Color::G),
                    'b' => Ok(Color::B),
                    'v' => Ok(Color::V),
                    _ => Err(Error::InvalidColor),
                })
                .try_collect()?,
        ))
    }
}

struct Solution;

impl Day for Solution {
    type Input = Input;
    type Answer1 = u32;
    type Answer2 = u32;

    fn part1(input: &Self::Input) -> Self::Answer1 {
        iter::once(Color::R)
            .chain(input.0.iter().copied())
            .tuple_windows()
            .map(Color::distance)
            .sum()
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        iter::once(Color::R)
            .chain(input.0.iter().copied().sorted_by(Color::furthest_compare))
            .tuple_windows()
            .map(Color::distance)
            .sum()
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

    #[test]
    fn part2() -> Result<(), Error> {
        assert_eq!(Solution::part2(&"rybryb".parse()?), 32);
        assert_eq!(Solution::part2(&"vrvbvg".parse()?), 33);
        assert_eq!(Solution::part2(&"groovyyoyo".parse()?), 55);
        assert_eq!(Solution::part2(&"roygbvroygbvroygbv".parse()?), 103);
        Ok(())
    }
}
