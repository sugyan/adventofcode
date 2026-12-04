use aoc2026::{Day, run};
use itertools::Itertools;
use std::{iter::Sum, str::FromStr};
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("invalid color")]
    InvalidColor,
}

#[derive(Clone, Copy, PartialEq)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
    Question,
}

#[derive(Clone)]
struct Barcode(Vec<Color>);

impl Barcode {
    fn shortest_instruction_length(&self) -> usize {
        let v = self
            .0
            .iter()
            .enumerate()
            .filter_map(|(i, &c)| {
                if matches!(c, Color::Question) {
                    None
                } else {
                    Some((i, c))
                }
            })
            .collect_vec();
        'outer: for i in 1..self.0.len() {
            let mut bucket = vec![None; i];
            for &(j, c) in &v {
                if bucket[j % i].is_none() {
                    bucket[j % i] = Some(c);
                } else if bucket[j % i] != Some(c) {
                    continue 'outer;
                }
            }
            return i;
        }
        self.0.len()
    }
}

impl FromStr for Barcode {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.chars()
            .map(|c| {
                Ok(match c {
                    'r' => Color::R,
                    'o' => Color::O,
                    'y' => Color::Y,
                    'g' => Color::G,
                    'b' => Color::B,
                    'v' => Color::V,
                    '?' => Color::Question,
                    _ => return Err(Error::InvalidColor),
                })
            })
            .try_collect()
            .map(Self)
    }
}

impl Sum for Barcode {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        Self(iter.flat_map(|b| b.0).collect())
    }
}

struct Input(Vec<Barcode>);

impl FromStr for Input {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.lines().map(Barcode::from_str).try_collect().map(Self)
    }
}

struct Solution;

impl Day for Solution {
    type Input = Input;
    type Answer1 = usize;
    type Answer2 = usize;

    fn part1(input: &Self::Input) -> Self::Answer1 {
        input
            .0
            .iter()
            .map(Barcode::shortest_instruction_length)
            .sum()
    }

    fn part2(input: &Self::Input) -> Self::Answer2 {
        input
            .0
            .iter()
            .cloned()
            .sum::<Barcode>()
            .shortest_instruction_length()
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
        assert_eq!(Solution::part1(&"rgbrgbrgbr".parse()?), 3);
        assert_eq!(Solution::part1(&"?rv".parse()?), 2);
        assert_eq!(Solution::part1(&"o??v???y".parse()?), 5);
        assert_eq!(Solution::part1(&"??bg?v??".parse()?), 4);
        assert_eq!(Solution::part1(&"??b?????".parse()?), 1);
        assert_eq!(Solution::part1(&"???".parse()?), 1);
        assert_eq!(
            Solution::part1(
                &r"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"
                .trim_start_matches('\n')
                .parse()?
            ),
            16
        );
        Ok(())
    }

    #[test]
    fn part2() -> Result<(), Error> {
        assert_eq!(
            Solution::part2(
                &r"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"
                .trim_start_matches('\n')
                .parse()?
            ),
            16
        );
        Ok(())
    }
}
