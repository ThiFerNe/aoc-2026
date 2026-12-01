use std::collections::HashMap;
use std::num::ParseIntError;

fn main() {
    aoc_2026::aoc!(INPUT, part1, part2);
}

const INPUT: &str = include_str!("../input/input.day01");

#[cfg(feature = "part1")]
fn part1(input: &str) -> u64 {
    // Took 11 minutes 5,73 seconds
    let mut ids = IDs::parse(input).into_vec();

    ids.sort_by_key(|e| e.1);
    ids.reverse();

    ids[0].0.parse().unwrap() * ids[1].0.parse().unwrap() * ids[2].0.parse().unwrap()
}

#[cfg(feature = "part2")]
fn part2(input: &str) -> u64 {
    // Took 4 minutes 10,38 seconds
    let mut ids = IDs::parse(input).into_vec();

    ids.sort_by_key(|e| e.1);

    ids[0].0.parse().unwrap() * ids[1].0.parse().unwrap() * ids[2].0.parse().unwrap()
}

struct IDs<'a>(HashMap<ID<'a>, u64>);

impl<'a> IDs<'a> {
    fn parse(input: &'a str) -> Self {
        Self(input.lines().map(ID).fold(HashMap::new(), |mut acc, x| {
            acc.entry(x).and_modify(|v| *v += 1).or_insert(1);
            acc
        }))
    }

    fn into_vec(self) -> Vec<(ID<'a>, u64)> {
        self.0.into_iter().collect()
    }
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

    #[test]
    fn test_part2() {
        // Arrange
        let input = include_str!("../input/example.day01");

        // Act
        let part2 = part2(input);

        // Assert
        assert_eq!(part2, 193050);
    }
}
