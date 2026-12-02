use std::str::FromStr;

fn main() {
    aoc_2026::aoc!(INPUT, part1);
}

const INPUT: &str = include_str!("../input/input.day02");

fn part1(input: &str) -> u64 {
    // Took 34 minutes 7,45 seconds
    let mut robot = Robot::new(input.trim().parse().unwrap());
    robot.run();
    robot.travel_distance
}

struct Robot {
    program_stream: Box<dyn Iterator<Item = Waypoint>>,
    current_position: Waypoint,
    travel_distance: u64,
}

impl Robot {
    fn new(program: Program) -> Self {
        Self {
            program_stream: Box::new(program.0.into_iter()),
            current_position: Waypoint::Red,
            travel_distance: 0,
        }
    }

    fn step(&mut self) -> ProgramState {
        let Some(current_instruction) = self.program_stream.next() else {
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
}
