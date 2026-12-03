use aoc2026::{Day, run};
use itertools::Itertools;
use std::{collections::HashSet, str::FromStr};
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("invalid character")]
    InvalidCharacter,
}

struct Input(Vec<Vec<bool>>);

impl Input {
    fn positions(&self) -> HashSet<(i32, i32)> {
        let mut positions = HashSet::new();
        for (i, row) in self.0.iter().enumerate() {
            for (j, &b) in row.iter().enumerate() {
                if b {
                    positions.insert((i as i32, j as i32));
                }
            }
        }
        positions
    }
    fn count_squares(&self, include_rotate: bool) -> usize {
        let positions = self.positions();
        positions
            .iter()
            .cartesian_product(positions.iter())
            .filter(|&((ax, ay), (bx, by))| {
                let (dx, dy) = (bx - ax, by - ay);
                (dx != 0 || dy != 0)
                    && (include_rotate || dx == 0 || dy == 0)
                    && [(bx - dy, by + dx), (ax - dy, ay + dx)]
                        .iter()
                        .all(|p| positions.contains(p))
            })
            .count()
            / 4
    }
}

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
    type Answer1 = usize;
    type Answer2 = usize;

    fn part1(input: &Self::Input) -> Self::Answer1 {
        input.count_squares(false)
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        input.count_squares(true)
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

    #[test]
    fn part2() -> Result<(), Error> {
        assert_eq!(
            Solution::part2(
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
            Solution::part2(
                &r"
.#...
....#
.....
#....
...#.
"
                .trim_start_matches('\n')
                .parse()?
            ),
            1
        );
        assert_eq!(
            Solution::part2(
                &r"
..#..
.....
#...#
.....
..#..
"
                .trim_start_matches('\n')
                .parse()?
            ),
            1
        );
        assert_eq!(
            Solution::part2(
                &r"
....#..
.......
#......
.......
......#
.......
..#....
"
                .trim_start_matches('\n')
                .parse()?
            ),
            1
        );
        assert_eq!(
            Solution::part2(
                &r"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"
                .trim_start_matches('\n')
                .parse()?
            ),
            6
        );
        assert_eq!(
            Solution::part2(
                &r"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"
                .trim_start_matches('\n')
                .parse()?
            ),
            6
        );
        assert_eq!(
            Solution::part2(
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
            5
        );
        assert_eq!(
            Solution::part2(
                &r"
#######
#######
#######
#######
#######
#######
#######
"
                .trim_start_matches('\n')
                .parse()?
            ),
            196
        );
        Ok(())
    }
}
