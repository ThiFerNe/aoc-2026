use std::str::FromStr;

fn main() {
    aoc_2026::aoc!(INPUT, part1);
}

const INPUT: &str = include_str!("../input/input.day03");

fn part1(input: &str) -> u64 {
    // Took 1 hour 17 minutes 1,79 seconds
    let map: TreeMap = input.parse().expect("Should parse fine");
    map.count_squares()
}

#[derive(Clone, Eq, PartialEq, Hash, Debug)]
struct TreeMap {
    map: Box<[Box<[Position]>]>,
    with_at_least_two_column_indices: Box<[usize]>,
    with_at_least_two_row_indices: Box<[usize]>,
}

impl TreeMap {
    fn new(map: Box<[Box<[Position]>]>) -> Self {
        let with_at_least_two_column_indices = (0..map[0].len())
            .map(|x| {
                (0..map.len())
                    .filter(|y| map[*y][x] == Position::Tree)
                    .count()
            })
            .enumerate()
            .filter(|(_, count)| *count >= 2)
            .map(|(index, _)| index)
            .collect();

        let with_at_least_two_row_indices = map
            .iter()
            .map(|row| row.iter().filter(|p| **p == Position::Tree).count())
            .enumerate()
            .filter(|(_, count)| *count >= 2)
            .map(|(index, _)| index)
            .collect();

        Self {
            map,
            with_at_least_two_column_indices,
            with_at_least_two_row_indices,
        }
    }

    fn iter_trees_with_2_per_column_and_row(&self) -> impl Iterator<Item = (X, Y)> {
        self.with_at_least_two_row_indices
            .iter()
            .flat_map(move |y| {
                self.with_at_least_two_column_indices
                    .iter()
                    .filter(move |x| self.map[*y][**x] == Position::Tree)
                    .map(move |x| (*x, *y))
            })
    }

    fn next_rightward_trees_with_2_per_column(&self, x: X, y: Y) -> impl Iterator<Item = X> {
        self.with_at_least_two_column_indices
            .iter()
            .filter(move |x_| **x_ > x)
            .filter(move |x| self.map[y][**x] == Position::Tree)
            .copied()
    }

    fn next_downward_trees(&self, y: Y, x1: X, x2: X) -> impl Iterator<Item = Y> {
        self.with_at_least_two_row_indices
            .iter()
            .filter(move |y_| **y_ > y)
            .filter(move |y| {
                self.map[**y][x1] == Position::Tree && self.map[**y][x2] == Position::Tree
            })
            .copied()
    }

    fn count_squares(&self) -> u64 {
        self.iter_trees_with_2_per_column_and_row()
            .flat_map(|(x1, y1)| {
                self.next_rightward_trees_with_2_per_column(x1, y1)
                    .flat_map(move |x2| {
                        self.next_downward_trees(y1, x1, x2)
                            .filter(move |y2| x2 - x1 == y2 - y1)
                    })
            })
            .count() as u64
    }
}

impl FromStr for TreeMap {
    type Err = ParseTreeMapError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::new(
            s.lines()
                .map(|line| {
                    line.chars()
                        .map(|c| c.try_into())
                        .collect::<Result<Box<[_]>, _>>()
                })
                .collect::<Result<Box<[_]>, _>>()?,
        ))
    }
}

type X = usize;
type Y = usize;

#[derive(thiserror::Error, Debug)]
enum ParseTreeMapError {
    #[error(transparent)]
    ParsePosition(#[from] ParsePositionError),
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum Position {
    Tree,
    Ground,
}

impl TryFrom<char> for Position {
    type Error = ParsePositionError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Position::Tree),
            '.' => Ok(Position::Ground),
            _ => Err(ParsePositionError::UnknownChar(value)),
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ParsePositionError {
    #[error("Unknown char '{0}'")]
    UnknownChar(char),
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1A: &str = "#...#
.....
.....
.....
#...#";

    const EXAMPLE_1B: &str = ".#..#
.....
.....
.#..#
.....";

    const EXAMPLE_1C: &str = ".....
.....
.##..
.##..
.....";

    const EXAMPLE_1D: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE_2A: &str = "#..#
.##.
.##.
#..#";

    const EXAMPLE_2B: &str = "#...#
.....
..#.#
.....
#.#.#";

    const EXAMPLE_2C: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const EXAMPLE_2D: &str = ".##..
.##.#
.....
#.##.
..##.";

    const EXAMPLE_5A: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const EXAMPLE_30A: &str = "#####
#####
#####
#####
#####";

    #[rstest::rstest]
    #[case(EXAMPLE_1A, 1)]
    #[case(EXAMPLE_1B, 1)]
    #[case(EXAMPLE_1C, 1)]
    #[case(EXAMPLE_1D, 1)]
    #[case(EXAMPLE_2A, 2)]
    #[case(EXAMPLE_2B, 2)]
    #[case(EXAMPLE_2C, 2)]
    #[case(EXAMPLE_2D, 2)]
    #[case(EXAMPLE_5A, 5)]
    #[case(EXAMPLE_30A, 30)]
    fn test_part1(#[case] input: &'static str, #[case] expected_output: u64) {
        // Act
        let output = part1(input);

        // Assert
        assert_eq!(output, expected_output);
    }
}
