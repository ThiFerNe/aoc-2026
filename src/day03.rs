use std::str::FromStr;

fn main() {
    // Refactored in 25 minutes 39,19 seconds
    aoc_2026::aoc!(INPUT, part1, part2);
}

const INPUT: &str = include_str!("../input/input.day03");

#[cfg(feature = "part1")]
fn part1(input: &str) -> u64 {
    // Took 1 hour 17 minutes 1,79 seconds
    let map: TreeMap = input.parse().expect("Should parse fine");
    map.count_all_squares(RotationPredicate::NotRotated)
}

#[cfg(feature = "part2")]
fn part2(input: &str) -> u64 {
    // Took 33 minutes 43,49 seconds
    let map: TreeMap = input.parse().expect("Should parse fine");
    map.count_all_squares(RotationPredicate::Any)
}

#[derive(Clone, Eq, PartialEq, Hash, Debug)]
struct TreeMap {
    map: Box<[Box<[Position]>]>,
    with_at_least_one_column_indices: Box<[usize]>,
    with_at_least_one_row_indices: Box<[usize]>,
}

impl TreeMap {
    fn new(map: Box<[Box<[Position]>]>) -> Self {
        let with_at_least_one_column_indices = (0..map[0].len())
            .map(|x| {
                (0..map.len())
                    .filter(|y| map[*y][x] == Position::Tree)
                    .count()
            })
            .enumerate()
            .filter(|(_, count)| *count >= 1)
            .map(|(index, _)| index)
            .collect();

        let with_at_least_one_row_indices = map
            .iter()
            .map(|row| row.iter().filter(|p| **p == Position::Tree).count())
            .enumerate()
            .filter(|(_, count)| *count >= 1)
            .map(|(index, _)| index)
            .collect();

        Self {
            map,
            with_at_least_one_column_indices,
            with_at_least_one_row_indices,
        }
    }

    fn count_all_squares(&self, rotation_predicate: RotationPredicate) -> u64 {
        self.iter_trees()
            .flat_map(|(x1, y1)| {
                self.next_right_bottom_tree(x1, y1)
                    .filter(move |(x2, _)| *x2 > x1)
                    .filter(move |(x2, y2)| {
                        let diff_x = x1.abs_diff(*x2);
                        let diff_y = y1.abs_diff(*y2);

                        if rotation_predicate == RotationPredicate::NotRotated
                            && diff_x != 0
                            && diff_y != 0
                        {
                            return false;
                        }

                        let Some(x3) = x2.checked_sub(diff_y) else {
                            return false;
                        };
                        let y3 = y2 + diff_x;

                        if self
                            .map
                            .get(y3)
                            .and_then(|row| row.get(x3))
                            .filter(|&p| *p == Position::Tree)
                            .is_none()
                        {
                            return false;
                        }

                        let Some(x4) = x3.checked_sub(diff_x) else {
                            return false;
                        };
                        let Some(y4) = y3.checked_sub(diff_y) else {
                            return false;
                        };

                        self.map
                            .get(y4)
                            .and_then(|row| row.get(x4))
                            .filter(|&p| *p == Position::Tree)
                            .is_some()
                    })
            })
            .count() as u64
    }

    fn iter_trees(&self) -> impl Iterator<Item = (X, Y)> {
        self.with_at_least_one_row_indices
            .iter()
            .flat_map(move |y| {
                self.with_at_least_one_column_indices
                    .iter()
                    .filter(move |x| self.map[*y][**x] == Position::Tree)
                    .map(move |x| (*x, *y))
            })
    }

    fn next_right_bottom_tree(&self, x1: X, y1: Y) -> impl Iterator<Item = (X, Y)> {
        self.with_at_least_one_row_indices
            .iter()
            .filter(move |y| **y >= y1)
            .flat_map(move |y| {
                self.with_at_least_one_column_indices
                    .iter()
                    .filter(move |x| **x >= x1)
                    .filter(move |x| !(**x == x1 && *y == y1))
                    .filter(move |x| self.map[*y][**x] == Position::Tree)
                    .map(move |x| (*x, *y))
            })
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

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum RotationPredicate {
    NotRotated,
    #[cfg(feature = "part2")]
    Any,
}

#[derive(thiserror::Error, Debug)]
pub enum ParsePositionError {
    #[error("Unknown char '{0}'")]
    UnknownChar(char),
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_A1A: &str = "#...#
.....
.....
.....
#...#";

    const EXAMPLE_A1B: &str = ".#..#
.....
.....
.#..#
.....";

    const EXAMPLE_A1C: &str = ".....
.....
.##..
.##..
.....";

    const EXAMPLE_A1D: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE_A2A: &str = "#..#
.##.
.##.
#..#";

    const EXAMPLE_A2B: &str = "#...#
.....
..#.#
.....
#.#.#";

    const EXAMPLE_A2C: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const EXAMPLE_A2D: &str = ".##..
.##.#
.....
#.##.
..##.";

    const EXAMPLE_A5A: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const EXAMPLE_A30A: &str = "#####
#####
#####
#####
#####";

    #[rstest::rstest]
    #[case(EXAMPLE_A1A, 1)]
    #[case(EXAMPLE_A1B, 1)]
    #[case(EXAMPLE_A1C, 1)]
    #[case(EXAMPLE_A1D, 1)]
    #[case(EXAMPLE_A2A, 2)]
    #[case(EXAMPLE_A2B, 2)]
    #[case(EXAMPLE_A2C, 2)]
    #[case(EXAMPLE_A2D, 2)]
    #[case(EXAMPLE_A5A, 5)]
    #[case(EXAMPLE_A30A, 30)]
    fn test_part1(#[case] input: &'static str, #[case] expected_output: u64) {
        // Act
        let output = part1(input);

        // Assert
        assert_eq!(output, expected_output);
    }

    const EXAMPLE_B1A: &str = "#...#
.....
.....
.....
#...#";

    const EXAMPLE_B1B: &str = ".#...
....#
.....
#....
...#.";

    const EXAMPLE_B1C: &str = "..#..
.....
#...#
.....
..#..";

    const EXAMPLE_B1D: &str = "....#..
.......
#......
.......
......#
.......
..#....";

    const EXAMPLE_B5A: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE_B6A: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const EXAMPLE_B6B: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const EXAMPLE_B196A: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[rstest::rstest]
    #[case(EXAMPLE_B1A, 1)]
    #[case(EXAMPLE_B1B, 1)]
    #[case(EXAMPLE_B1C, 1)]
    #[case(EXAMPLE_B1D, 1)]
    #[case(EXAMPLE_B5A, 5)]
    #[case(EXAMPLE_B6A, 6)]
    #[case(EXAMPLE_B6B, 6)]
    #[case(EXAMPLE_B196A, 196)]
    fn test_part2(#[case] input: &'static str, #[case] expected_output: u64) {
        // Act
        let output = part2(input);

        // Assert
        assert_eq!(output, expected_output);
    }
}
