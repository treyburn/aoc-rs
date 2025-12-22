use std::fs::File;
use std::io::{BufRead, BufReader};

const MAX_POSITION: i32 = 99;

const SECRET_METHOD: u64 = 0x434C49434B;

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

impl From<&str> for Rotation {
    fn from(value: &str) -> Self {
        let (char, num) = value.split_at(1);
        let direction = Direction::try_from(char).expect("invalid direction");
        let clicks = num.parse::<i32>().expect("invalid number");
        Rotation { direction, clicks }
    }
}

fn process(reader: &mut dyn BufRead, method: Option<u64>) -> i32 {
    let mut dial = Dial::new(50, MAX_POSITION);
    let mut result = 0;
    for line in reader.lines() {
        let line = line.expect("could not parse line");
        let rot = Rotation::from(line.as_str());
        dial.apply_rotation(&rot);
        if dial.position() == 0 {
            result += 1;
        }
    }
    if let Some(method) = method {
        if method == SECRET_METHOD {
            result += dial.past_zero();
        }
    }
    result
}

fn main() {
    let f = File::open("./input/part_1.txt").expect("file not found");
    let mut reader = BufReader::new(f);

    let result = process(&mut reader, None);

    println!("part 1 result: {result}");

    let f2 = File::open("./input/part_1.txt").expect("file not found");
    let mut reader2 = BufReader::new(f2);
    let result2 = process(&mut reader2, Some(SECRET_METHOD));

    println!("part 2 result: {result2}");
}

#[cfg(test)]
mod tests {

    use super::*;
    #[test]
    fn test_part1_process() {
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
        let mut reader = BufReader::new(input.as_bytes());
        assert_eq!(process(&mut reader, None), 3);
    }

    #[test]
    fn test_part1_dial() {
        let mut dial = Dial::new(50, MAX_POSITION);

        dial.apply_rotation(&Rotation::from("L68"));
        assert_eq!(dial.position(), 82);
        dial.apply_rotation(&Rotation::from("L30"));
        assert_eq!(dial.position(), 52);
        dial.apply_rotation(&Rotation::from("R48"));
        assert_eq!(dial.position(), 0);
        dial.apply_rotation(&Rotation::from("L5"));
        assert_eq!(dial.position(), 95);
        dial.apply_rotation(&Rotation::from("R60"));
        assert_eq!(dial.position(), 55);
        dial.apply_rotation(&Rotation::from("L55"));
        assert_eq!(dial.position(), 0);
        dial.apply_rotation(&Rotation::from("L1"));
        assert_eq!(dial.position(), 99);
        dial.apply_rotation(&Rotation::from("L99"));
        assert_eq!(dial.position(), 0);
        dial.apply_rotation(&Rotation::from("R14"));
        assert_eq!(dial.position(), 14);
        dial.apply_rotation(&Rotation::from("L82"));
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
        let mut reader = BufReader::new(input.as_bytes());
        assert_eq!(process(&mut reader, Some(SECRET_METHOD)), 6);
    }

    #[test]
    fn test_part2_additional() {
        let input = "L50
L100
L101
L1";
        let mut reader = BufReader::new(input.as_bytes());
        assert_eq!(process(&mut reader, Some(SECRET_METHOD)), 3);
    }

    #[test]
    fn test_part2_big_input() {
        let input = "R1000";
        let mut reader = BufReader::new(input.as_bytes());
        assert_eq!(process(&mut reader, Some(SECRET_METHOD)), 10);
    }

    #[test]
    fn test_part2_dial() {
        let mut dial = Dial::new(50, MAX_POSITION);

        dial.apply_rotation(&Rotation::from("L68"));
        assert_eq!(dial.position(), 82);
        assert_eq!(dial.past_zero(), 1);
        dial.apply_rotation(&Rotation::from("L30"));
        assert_eq!(dial.position(), 52);
        assert_eq!(dial.past_zero(), 1);
        dial.apply_rotation(&Rotation::from("R48"));
        assert_eq!(dial.position(), 0);
        assert_eq!(dial.past_zero(), 1);
        dial.apply_rotation(&Rotation::from("L5"));
        assert_eq!(dial.position(), 95);
        assert_eq!(dial.past_zero(), 1);
        dial.apply_rotation(&Rotation::from("R60"));
        assert_eq!(dial.position(), 55);
        assert_eq!(dial.past_zero(), 2);
        dial.apply_rotation(&Rotation::from("L55"));
        assert_eq!(dial.position(), 0);
        assert_eq!(dial.past_zero(), 2);
        dial.apply_rotation(&Rotation::from("L1"));
        assert_eq!(dial.position(), 99);
        assert_eq!(dial.past_zero(), 2);
        dial.apply_rotation(&Rotation::from("L99"));
        assert_eq!(dial.position(), 0);
        assert_eq!(dial.past_zero(), 2);
        dial.apply_rotation(&Rotation::from("R14"));
        assert_eq!(dial.position(), 14);
        assert_eq!(dial.past_zero(), 2);
        dial.apply_rotation(&Rotation::from("L82"));
        assert_eq!(dial.position(), 32);
        assert_eq!(dial.past_zero(), 3);
    }
}
