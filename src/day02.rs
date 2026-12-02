#[cfg(feature = "part2")]
use std::collections::HashMap;
use std::str::FromStr;

fn main() {
    aoc_2026::aoc!(INPUT, part1, part2);
}

const INPUT: &str = include_str!("../input/input.day02");

#[cfg(feature = "part1")]
fn part1(input: &str) -> u64 {
    // Took 34 minutes 7,45 seconds
    let program: Program = input.trim().parse().unwrap();
    let mut robot = Robot::<SimpleProgramStream>::new(program.into());
    robot.run();
    robot.travel_distance
}

#[cfg(feature = "part2")]
fn part2(input: &str) -> u64 {
    // Took 20 minutes 43,04 seconds
    let program: Program = input.trim().parse().unwrap();
    let mut robot = Robot::<FurthestProgramStream>::new(program.into());
    robot.run();
    robot.travel_distance
}

struct Robot<PS>
where
    PS: ProgramStream,
{
    program_stream: PS,
    current_position: Waypoint,
    travel_distance: u64,
}

impl<PS> Robot<PS>
where
    PS: ProgramStream,
{
    fn new(program_stream: PS) -> Self {
        Self {
            program_stream,
            current_position: Waypoint::Red,
            travel_distance: 0,
        }
    }

    fn step(&mut self) -> ProgramState {
        let Some(current_instruction) = self.program_stream.next(self.current_position) else {
            return ProgramState::Finished;
        };

        let distance = self.current_position.distance_to(current_instruction);

        self.travel_distance += distance;
        self.current_position = current_instruction;

        ProgramState::Ongoing
    }

    fn run(&mut self) {
        while self.step() != ProgramState::Finished {}
    }
}

trait ProgramStream {
    fn next(&mut self, current_position: Waypoint) -> Option<Waypoint>;
}

#[cfg(feature = "part1")]
struct SimpleProgramStream(Box<dyn Iterator<Item = Waypoint>>);

#[cfg(feature = "part1")]
impl ProgramStream for SimpleProgramStream {
    fn next(&mut self, _current_position: Waypoint) -> Option<Waypoint> {
        self.0.next()
    }
}

#[cfg(feature = "part1")]
impl From<Program> for SimpleProgramStream {
    fn from(value: Program) -> Self {
        Self(Box::new(value.0.into_iter()))
    }
}

#[cfg(feature = "part2")]
struct FurthestProgramStream(HashMap<Waypoint, u64>);

#[cfg(feature = "part2")]
impl ProgramStream for FurthestProgramStream {
    fn next(&mut self, current_position: Waypoint) -> Option<Waypoint> {
        let (next_waypoint, _) = self.0.iter().fold(None, |mut acc, (instruction, count)| {
            if *count > 0 {
                if let Some((_, last_distance)) = &acc {
                    if current_position.distance_to(*instruction) > *last_distance {
                        acc = Some((*instruction, current_position.distance_to(*instruction)));
                    }
                } else {
                    acc = Some((*instruction, current_position.distance_to(*instruction)));
                }
            }
            acc
        })?;
        self.0.entry(next_waypoint).and_modify(|n| *n -= 1);
        Some(next_waypoint)
    }
}

#[cfg(feature = "part2")]
impl From<Program> for FurthestProgramStream {
    fn from(value: Program) -> Self {
        Self(value.0.into_iter().fold(HashMap::new(), |mut acc, x| {
            acc.entry(x).and_modify(|n| *n += 1).or_insert(1);
            acc
        }))
    }
}

#[derive(Clone, Eq, PartialEq, Hash, Debug)]
struct Program(Box<[Waypoint]>);

impl FromStr for Program {
    type Err = ParseProgramError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.chars()
                .map(Waypoint::try_from)
                .collect::<Result<Box<[_]>, _>>()?,
        ))
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ParseProgramError {
    #[error(transparent)]
    ParseWaypoint(#[from] ParseWaypointError),
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum ProgramState {
    Ongoing,
    Finished,
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn distance_to(self, target: Waypoint) -> u64 {
        let number = |w: Waypoint| -> u64 {
            match w {
                Waypoint::Red => 0,
                Waypoint::Orange => 1,
                Waypoint::Yellow => 2,
                Waypoint::Green => 3,
                Waypoint::Blue => 4,
                Waypoint::Violet => 5,
            }
        };
        let self_number = number(self);
        let target_number = number(target);

        let distance = target_number as i64 - self_number as i64;
        if distance == 0 {
            6
        } else if distance < 0 {
            (distance + 6) as u64
        } else {
            distance as u64
        }
    }
}

impl TryFrom<char> for Waypoint {
    type Error = ParseWaypointError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(ParseWaypointError::UnknownWaypoint(value)),
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ParseWaypointError {
    #[error("Provided waypoint is unknown: {0}")]
    UnknownWaypoint(char),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        // Act
        let part1_a = part1("obbvb");
        let part1_b = part1("roygbv");
        let part1_c = part1("vbgyor");
        let part1_d = part1("vvvvvv");

        // Assert
        assert_eq!(part1_a, 16);
        assert_eq!(part1_b, 11);
        assert_eq!(part1_c, 30);
        assert_eq!(part1_d, 35);
    }

    #[test]
    fn test_part2() {
        // Act
        let part1_a = part2("rybryb");
        let part1_b = part2("vrvbvg");
        let part1_c = part2("groovyyoyo");
        let part1_d = part2("roygbvroygbvroygbv");

        // Assert
        assert_eq!(part1_a, 32);
        assert_eq!(part1_b, 33);
        assert_eq!(part1_c, 55);
        assert_eq!(part1_d, 103);
    }
}
