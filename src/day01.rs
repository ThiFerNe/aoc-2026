use std::collections::HashMap;
use std::num::ParseIntError;

fn main() {
    aoc_2026::aoc!(INPUT, part1);
}

const INPUT: &str = include_str!("../input/input.day01");

fn part1(input: &str) -> u64 {
    // Took 11 minutes 5,73 seconds
    let mut ids = input
        .lines()
        .map(ID)
        .fold(HashMap::new(), |mut acc, x| {
            acc.entry(x).and_modify(|v| *v += 1).or_insert(1);
            acc
        })
        .into_iter()
        .collect::<Vec<_>>();

    ids.sort_by_key(|e| e.1);
    ids.reverse();

    ids[0].0.parse().unwrap() * ids[1].0.parse().unwrap() * ids[2].0.parse().unwrap()
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
struct ID<'a>(&'a str);

impl<'a> ID<'a> {
    fn parse(&self) -> Result<u64, ParseIDError> {
        self.0.parse().map_err(ParseIDError::Parse)
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ParseIDError {
    #[error("Failed to parse: {0}")]
    Parse(#[from] ParseIntError),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        // Arrange
        let input = include_str!("../input/example.day01");

        // Act
        let part1 = part1(input);

        // Assert
        assert_eq!(part1, 186276);
    }
}
