use std::fs::File;
use std::io::{BufRead, BufReader};

const MAX_POSITION: i32 = 99;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
}

impl TryFrom<&str> for Direction {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "L" => Ok(Direction::Left),
            "R" => Ok(Direction::Right),
            _ => Err(format!("invalid direction: {value}")),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Rotation {
    direction: Direction,
    clicks: i32,
}

impl TryFrom<&str> for Rotation {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let (char, num) = value.split_at(1);
        let direction = Direction::try_from(char)?;
        let clicks = num
            .parse::<i32>()
            .map_err(|_| format!("invalid number: {num}"))?;
        Ok(Rotation { direction, clicks })
    }
}

struct Dial {
    position: i32,
    max_position: i32,
    zero_crossings: i32,
}

impl Dial {
    fn new(position: i32, max_position: i32) -> Self {
        Dial {
            position,
            max_position,
            zero_crossings: 0,
        }
    }

    fn apply_rotation(&mut self, rotation: &Rotation) {
        match rotation.direction {
            Direction::Left => {
                let clicks_to_zero = if self.position == 0 {
                    rotation.clicks / (self.max_position + 1)
                } else if rotation.clicks >= self.position {
                    (rotation.clicks - self.position) / (self.max_position + 1) + 1
                } else {
                    0
                };
                self.zero_crossings += clicks_to_zero;
                self.position -= rotation.clicks % (self.max_position + 1);
            }
            Direction::Right => {
                let distance_to_zero = (self.max_position + 1 - self.position) % (self.max_position + 1);
                let clicks_to_zero = if distance_to_zero == 0 {
                    rotation.clicks / (self.max_position + 1)
                } else if rotation.clicks >= distance_to_zero {
                    (rotation.clicks - distance_to_zero) / (self.max_position + 1) + 1
                } else {
                    0
                };
                self.zero_crossings += clicks_to_zero;
                self.position += rotation.clicks % (self.max_position + 1);
            }
        }

        if self.position < 0 {
            self.position += self.max_position + 1;
        } else if self.position > self.max_position {
            self.position -= self.max_position + 1;
        }
        if self.position == 0 {
            self.zero_crossings -= 1;
        }
    }

    fn position(&self) -> i32 {
        self.position
    }

    fn past_zero(&self) -> i32 {
        self.zero_crossings
    }
}

/// Parse input into a vector of rotations
fn parse_input(reader: impl BufRead) -> Vec<Rotation> {
    reader
        .lines()
        .filter_map(|line| line.ok())
        .map(|line| Rotation::try_from(line.as_str()).expect(format!("invalid line: {line}").as_str()))
        .collect()
}

/// Solve part 1: count how many times the dial lands on 0
fn solve_part1(rotations: &[Rotation]) -> i32 {
    let mut dial = Dial::new(50, MAX_POSITION);
    rotations
        .iter()
        .filter(|rot| {
            dial.apply_rotation(rot);
            dial.position() == 0
        })
        .count() as i32
}

/// Solve part 2: count all times the dial points at 0 (landings + crossings during rotation)
fn solve_part2(rotations: &[Rotation]) -> i32 {
    let mut dial = Dial::new(50, MAX_POSITION);
    let landings = rotations
        .iter()
        .filter(|rot| {
            dial.apply_rotation(rot);
            dial.position() == 0
        })
        .count() as i32;

    landings + dial.past_zero()
}

fn main() {
    let f = File::open("./input/part_1.txt").expect("file not found");
    let reader = BufReader::new(f);

    // Parse once, solve both parts
    let rotations = parse_input(reader);

    let part1 = solve_part1(&rotations);
    let part2 = solve_part2(&rotations);

    println!("part 1 result: {part1}");
    println!("part 2 result: {part2}");
}

#[cfg(test)]
mod tests {

    use super::*;
    #[test]
    fn test_part1() {
        let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";
        let reader = BufReader::new(input.as_bytes());
        let rotations = parse_input(reader);
        assert_eq!(solve_part1(&rotations), 3);
    }

    #[test]
    fn test_part1_dial() {
        let mut dial = Dial::new(50, MAX_POSITION);

        dial.apply_rotation(&Rotation::try_from("L68").expect("invalid rotation"));
        assert_eq!(dial.position(), 82);
        dial.apply_rotation(&Rotation::try_from("L30").expect("invalid rotation"));
        assert_eq!(dial.position(), 52);
        dial.apply_rotation(&Rotation::try_from("R48").expect("invalid rotation"));
        assert_eq!(dial.position(), 0);
        dial.apply_rotation(&Rotation::try_from("L5").expect("invalid rotation"));
        assert_eq!(dial.position(), 95);
        dial.apply_rotation(&Rotation::try_from("R60").expect("invalid rotation"));
        assert_eq!(dial.position(), 55);
        dial.apply_rotation(&Rotation::try_from("L55").expect("invalid rotation"));
        assert_eq!(dial.position(), 0);
        dial.apply_rotation(&Rotation::try_from("L1").expect("invalid rotation"));
        assert_eq!(dial.position(), 99);
        dial.apply_rotation(&Rotation::try_from("L99").expect("invalid rotation"));
        assert_eq!(dial.position(), 0);
        dial.apply_rotation(&Rotation::try_from("R14").expect("invalid rotation"));
        assert_eq!(dial.position(), 14);
        dial.apply_rotation(&Rotation::try_from("L82").expect("invalid rotation"));
        assert_eq!(dial.position(), 32);
    }

    #[test]
    fn test_part2() {
        let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";
        let reader = BufReader::new(input.as_bytes());
        let rotations = parse_input(reader);
        assert_eq!(solve_part2(&rotations), 6);
    }

    #[test]
    fn test_part2_additional() {
        let input = "L50
L100
L101
L1";
        let reader = BufReader::new(input.as_bytes());
        let rotations = parse_input(reader);
        assert_eq!(solve_part2(&rotations), 3);
    }

    #[test]
    fn test_part2_big_input() {
        let input = "R1000";
        let reader = BufReader::new(input.as_bytes());
        let rotations = parse_input(reader);
        assert_eq!(solve_part2(&rotations), 10);
    }

    #[test]
    fn test_part2_dial() {
        let mut dial = Dial::new(50, MAX_POSITION);

        dial.apply_rotation(&Rotation::try_from("L68").expect("invalid rotation"));
        assert_eq!(dial.position(), 82);
        assert_eq!(dial.past_zero(), 1);
        dial.apply_rotation(&Rotation::try_from("L30").expect("invalid rotation"));
        assert_eq!(dial.position(), 52);
        assert_eq!(dial.past_zero(), 1);
        dial.apply_rotation(&Rotation::try_from("R48").expect("invalid rotation"));
        assert_eq!(dial.position(), 0);
        assert_eq!(dial.past_zero(), 1);
        dial.apply_rotation(&Rotation::try_from("L5").expect("invalid rotation"));
        assert_eq!(dial.position(), 95);
        assert_eq!(dial.past_zero(), 1);
        dial.apply_rotation(&Rotation::try_from("R60").expect("invalid rotation"));
        assert_eq!(dial.position(), 55);
        assert_eq!(dial.past_zero(), 2);
        dial.apply_rotation(&Rotation::try_from("L55").expect("invalid rotation"));
        assert_eq!(dial.position(), 0);
        assert_eq!(dial.past_zero(), 2);
        dial.apply_rotation(&Rotation::try_from("L1").expect("invalid rotation"));
        assert_eq!(dial.position(), 99);
        assert_eq!(dial.past_zero(), 2);
        dial.apply_rotation(&Rotation::try_from("L99").expect("invalid rotation"));
        assert_eq!(dial.position(), 0);
        assert_eq!(dial.past_zero(), 2);
        dial.apply_rotation(&Rotation::try_from("R14").expect("invalid rotation"));
        assert_eq!(dial.position(), 14);
        assert_eq!(dial.past_zero(), 2);
        dial.apply_rotation(&Rotation::try_from("L82").expect("invalid rotation"));
        assert_eq!(dial.position(), 32);
        assert_eq!(dial.past_zero(), 3);
    }
}
