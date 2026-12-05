use std::str::FromStr;

fn main() {
    aoc_2026::aoc!(INPUT, part1, part2);
}

const INPUT: &str = include_str!("../input/input.day04");

#[cfg(feature = "part1")]
fn part1(input: &str) -> u64 {
    // Took 1 hour 3 minutes 49,25 seconds
    let list: BarcodeList = input.parse().expect("Should parse");
    list.number_of_required_reproduction_instructions()
}

#[cfg(feature = "part2")]
fn part2(input: &str) -> u64 {
    // Took 2 minutes 15,06 seconds
    let input = input.chars().filter(|c| *c != '\n').collect::<String>();
    let list: BarcodeList = input.parse().expect("Should parse");
    list.number_of_required_reproduction_instructions()
}

#[derive(Clone, Eq, PartialEq, Hash, Debug)]
struct BarcodeList(Box<[Barcode]>);

impl BarcodeList {
    fn number_of_required_reproduction_instructions(&self) -> u64 {
        self.0
            .iter()
            .map(|barcode| barcode.number_of_required_reproduction_instructions())
            .sum()
    }
}

impl FromStr for BarcodeList {
    type Err = ParseBarcodeListError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.lines()
                .map(|line| line.parse())
                .collect::<Result<_, _>>()?,
        ))
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ParseBarcodeListError {
    #[error(transparent)]
    ParseBarcode(#[from] ParseBarcodeError),
}

#[derive(Clone, Eq, PartialEq, Hash, Debug)]
struct Barcode(Box<[BarcodePart]>);

impl Barcode {
    fn number_of_required_reproduction_instructions(&self) -> u64 {
        let mut final_pattern = Vec::with_capacity(self.0.len());
        final_pattern.push(*self.0.first().expect("Should not be an empty barcode"));

        for barcode_index in 1..self.0.len() {
            let mut current_pattern = final_pattern.clone();
            let mut fits = true;

            for pattern_index in 0..current_pattern.len() {
                let mut search_barcode_index = pattern_index + current_pattern.len();

                while search_barcode_index < self.0.len() {
                    if self.0[search_barcode_index].is_comparable_to(current_pattern[pattern_index])
                    {
                        if current_pattern[pattern_index] == BarcodePart::Undetermined {
                            current_pattern[pattern_index] = self.0[search_barcode_index];
                        }
                    } else {
                        fits = false;
                    }

                    search_barcode_index += current_pattern.len();
                }
            }

            if fits {
                break;
            } else {
                final_pattern.push(self.0[barcode_index]);
            }
        }

        final_pattern.len() as u64
    }
}

impl FromStr for Barcode {
    type Err = ParseBarcodeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.chars()
                .map(|part| part.try_into())
                .collect::<Result<_, _>>()?,
        ))
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ParseBarcodeError {
    #[error(transparent)]
    ParseBarcodePart(#[from] ParseBarcodePartError),
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum BarcodePart {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Undetermined,
}

impl BarcodePart {
    fn is_comparable_to(self, other: Self) -> bool {
        match (self, other) {
            (Self::Undetermined, _) | (_, Self::Undetermined) => true,
            (a, b) => a == b,
        }
    }
}

impl TryFrom<char> for BarcodePart {
    type Error = ParseBarcodePartError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            '?' => Ok(Self::Undetermined),
            _ => Err(ParseBarcodePartError::UnknownPart(value)),
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ParseBarcodePartError {
    #[error("Barcode part '{0}' is unknown")]
    UnknownPart(char),
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_part1(#[case] input: &str, #[case] expected_output: u64) {
        // Act
        let output = part1(input);

        // Assert
        assert_eq!(expected_output, output);
    }

    #[test]
    fn test_part2() {
        // Arrange
        let input = "rro??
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
?r??v?r";

        // Act
        let output = part2(input);

        // Assert
        assert_eq!(output, 16);
    }
}
