use aoc2026::{Day, run};
use itertools::Itertools;
use std::str::FromStr;
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("invalid character")]
    InvalidCharacter,
}

struct Input(Vec<Vec<bool>>);

impl FromStr for Input {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.lines()
            .map(|line| {
                line.chars()
                    .map(|c| match c {
                        '#' => Ok(true),
                        '.' => Ok(false),
                        _ => Err(Error::InvalidCharacter),
                    })
                    .try_collect()
            })
            .try_collect()
            .map(Input)
    }
}

struct Solution;

impl Day for Solution {
    type Input = Input;
    type Answer1 = u32;
    type Answer2 = u32;

    fn part1(input: &Self::Input) -> Self::Answer1 {
        let (rows, cols) = (input.0.len(), input.0[0].len());
        let mut count = 0;
        for i in 0..rows - 1 {
            for j in 0..cols - 1 {
                if !input.0[i][j] {
                    continue;
                }
                for k in 1..(rows - i).min(cols - j) {
                    if input.0[i + k][j] && input.0[i][j + k] && input.0[i + k][j + k] {
                        count += 1;
                    }
                }
            }
        }
        count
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
        assert_eq!(
            Solution::part1(
                &r"
#...#
.....
.....
.....
#...#
"
                .trim_start_matches('\n')
                .parse()?
            ),
            1
        );
        assert_eq!(
            Solution::part1(
                &r"
.#..#
.....
.....
.#..#
.....
"
                .trim_start_matches('\n')
                .parse()?
            ),
            1
        );
        assert_eq!(
            Solution::part1(
                &r"
.....
.....
.##..
.##..
.....
"
                .trim_start_matches('\n')
                .parse()?
            ),
            1
        );
        assert_eq!(
            Solution::part1(
                &r"
#.###
.##.#
##.##
.#.#.
.##.#
"
                .trim_start_matches('\n')
                .parse()?
            ),
            1
        );
        assert_eq!(
            Solution::part1(
                &r"
#..#
.##.
.##.
#..#
"
                .trim_start_matches('\n')
                .parse()?
            ),
            2
        );
        assert_eq!(
            Solution::part1(
                &r"
#...#
.....
..#.#
.....
#.#.#
"
                .trim_start_matches('\n')
                .parse()?
            ),
            2
        );
        assert_eq!(
            Solution::part1(
                &r"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"
                .trim_start_matches('\n')
                .parse()?
            ),
            2
        );
        assert_eq!(
            Solution::part1(
                &r"
.##..
.##.#
.....
#.##.
..##.
"
                .trim_start_matches('\n')
                .parse()?
            ),
            2
        );
        assert_eq!(
            Solution::part1(
                &r"
#.#.#
.....
#.#.#
.....
#.#.#
"
                .trim_start_matches('\n')
                .parse()?
            ),
            5
        );
        assert_eq!(
            Solution::part1(
                &r"
#####
#####
#####
#####
#####
"
                .trim_start_matches('\n')
                .parse()?
            ),
            30
        );
        Ok(())
    }
}
