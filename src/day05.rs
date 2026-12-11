#[cfg(feature = "part1")]
use std::cmp::Ordering;
#[cfg(feature = "part1")]
use std::collections::HashMap;
#[cfg(feature = "part2")]
use std::collections::VecDeque;
#[cfg(feature = "part1")]
use std::iter::once;
use std::num::ParseIntError;
use std::str::FromStr;

#[cfg(feature = "part1")]
use itertools::Itertools;

fn main() {
    aoc_2026::aoc!(INPUT, part1, part2);
}

const INPUT: &str = include_str!("../input/input.day05");

#[cfg(feature = "part1")]
fn part1(input: &str) -> u64 {
    // Took 52 minutes 15,17 seconds
    let buttons = AvailableButtons::from_str(input).unwrap();
    let possible_ways = vec![once(None).chain(buttons.0.into_iter().map(Some)); 3]
        .into_iter()
        .multi_cartesian_product()
        .map(|mut buttons| {
            buttons.sort_by(|left, right| match (left, right) {
                (None, None) | (Some(_), Some(_)) => Ordering::Equal,
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
            });
            buttons
        })
        .unique()
        .map(|buttons| {
            let mut microwave = FancyMicrowave::new();
            for button in buttons.clone().into_iter().flatten() {
                microwave.apply_button(button);
            }
            (microwave.0, buttons)
        })
        .fold(
            HashMap::<u64, Vec<Vec<Option<Button>>>>::new(),
            |mut acc, (pushes, buttons)| {
                acc.entry(pushes)
                    .and_modify(|e| e.push(buttons.clone()))
                    .or_insert(vec![buttons]);
                acc
            },
        );
    possible_ways.keys().sum::<u64>()
}

#[cfg(feature = "part2")]
fn part2(input: &str) -> u64 {
    // Took 44 minutes 20,29 seconds
    // Three different attempts with each: 21 minutes 2,15 seconds + 17 minutes 14,53 seconds + 6 minutes 3,61 seconds

    let buttons = AvailableButtons::from_str(input).unwrap();

    let mut reachable_numbers = Vec::new();
    let mut unchecked_numbers = VecDeque::from(vec![0]);

    while let Some(unchecked_number) = unchecked_numbers.pop_front() {
        let microwave = FancyMicrowave::with(unchecked_number);
        for button in &buttons.0 {
            let mut current_microwave = microwave;
            current_microwave.apply_button(*button);
            let new_number = current_microwave.0;
            if new_number < 10_000 && !reachable_numbers.contains(&new_number) {
                reachable_numbers.push(new_number);
                unchecked_numbers.push_back(new_number);
            }
        }
    }

    reachable_numbers.iter().sum()
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct FancyMicrowave(u64);

impl FancyMicrowave {
    #[cfg(feature = "part1")]
    fn new() -> Self {
        Self(0)
    }

    #[cfg(feature = "part2")]
    fn with(value: u64) -> Self {
        Self(value)
    }

    fn apply_button(&mut self, button: Button) {
        match button {
            Button::Append(number) => self.0 = self.0 * 10 + number as u64,
            Button::Multiply { with } => self.0 *= with as u64,
            Button::Divide { by } => self.0 /= by as u64,
            Button::Replace { search, replace } => {
                self.0 = self
                    .0
                    .to_string()
                    .replace(&search.to_string(), &replace.to_string())
                    .parse()
                    .unwrap()
            }
            Button::ConvertToOctal => self.0 = format!("{:o}", self.0).parse().unwrap(),
            Button::Backspace => self.0 /= 10,
        }
    }
}

#[derive(Clone, Eq, PartialEq, Hash, Debug)]
struct AvailableButtons(Box<[Button]>);

impl FromStr for AvailableButtons {
    type Err = ParseAvailableButtonsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.split_ascii_whitespace()
                .map(Button::from_str)
                .collect::<Result<_, _>>()?,
        ))
    }
}

#[derive(thiserror::Error, Debug)]
enum ParseAvailableButtonsError {
    #[error(transparent)]
    ParseButton(#[from] ParseButtonError),
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum Button {
    Append(u8),
    Multiply { with: u8 },
    Divide { by: u8 },
    Replace { search: u8, replace: u8 },
    ConvertToOctal,
    Backspace,
}

impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s
            .strip_prefix("[")
            .ok_or(ParseButtonError::MissingBracketPrefix)?
            .strip_suffix("]")
            .ok_or(ParseButtonError::MissingBracketSuffix)?;
        if let Some(multiply) = s.strip_prefix("*") {
            Ok(Self::Multiply {
                with: multiply.parse().map_err(ParseButtonError::ParseNumber)?,
            })
        } else if let Some(divide) = s.strip_prefix("/") {
            Ok(Self::Divide {
                by: divide.parse().map_err(ParseButtonError::ParseNumber)?,
            })
        } else if s == "oct" {
            Ok(Self::ConvertToOctal)
        } else if s == "bksp" {
            Ok(Self::Backspace)
        } else if s.contains("->") {
            let parts = s.splitn(2, "->").collect::<Box<[_]>>();
            Ok(Self::Replace {
                search: parts[0].parse().map_err(ParseButtonError::ParseNumber)?,
                replace: parts[1].parse().map_err(ParseButtonError::ParseNumber)?,
            })
        } else {
            Ok(Self::Append(
                s.parse().map_err(ParseButtonError::ParseNumber)?,
            ))
        }
    }
}

#[derive(thiserror::Error, Debug)]
enum ParseButtonError {
    #[error("Missing bracket prefix")]
    MissingBracketPrefix,

    #[error("Missing bracket suffix")]
    MissingBracketSuffix,

    #[error("Failed to parse number: {0}")]
    ParseNumber(#[source] ParseIntError),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        // Arrange
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        // Act
        let output = part1(input);

        // Assert
        assert_eq!(output, 4268);
    }

    #[test]
    fn test_part2() {
        // Arrange
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        // Act
        let output = part2(input);

        // Assert
        assert_eq!(output, 35332647);
    }
}
