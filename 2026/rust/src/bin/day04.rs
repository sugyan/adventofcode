use aoc2026::{Day, run};
use itertools::Itertools;
use std::str::FromStr;
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {}

struct Barcode(Vec<char>);

impl Barcode {
    fn shortest_instruction_length(&self) -> usize {
        let v = self
            .0
            .iter()
            .enumerate()
            .filter_map(|(i, &c)| if c != '?' { Some((i, c)) } else { None })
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
        Ok(Self(s.chars().collect()))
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
    type Answer2 = u32;

    fn part1(input: &Self::Input) -> Self::Answer1 {
        input
            .0
            .iter()
            .map(Barcode::shortest_instruction_length)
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

    fn example_input() -> Result<Input, Error> {
        r"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"
        .trim_start_matches('\n')
        .parse()
    }

    #[test]
    fn part1() -> Result<(), Error> {
        assert_eq!(Solution::part1(&"rgbrgbrgbr".parse()?), 3);
        assert_eq!(Solution::part1(&"?rv".parse()?), 2);
        assert_eq!(Solution::part1(&"o??v???y".parse()?), 5);
        assert_eq!(Solution::part1(&"??bg?v??".parse()?), 4);
        assert_eq!(Solution::part1(&"??b?????".parse()?), 1);
        assert_eq!(Solution::part1(&"???".parse()?), 1);
        assert_eq!(Solution::part1(&example_input()?), 16);
        Ok(())
    }
}
