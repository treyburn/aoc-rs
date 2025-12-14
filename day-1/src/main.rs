use std::fs::File;
use std::io::{BufRead, BufReader};

const MAX_POSITION: i32 = 99;

const SECRET_METHOD: u64 = 0x434C49434B;

enum Direction {
    Left,
    Right,
}

impl From<&str> for Direction {
    fn from(value: &str) -> Self {
        match value {
            "L" => Direction::Left,
            "R" => Direction::Right,
            _ => panic!("invalid direction: {value}"),
        }
    }
}
struct Rotation {
    direction: Direction,
    clicks: i32,
}

struct Dial {
    position: i32,
    max_position: i32,
    zeroed: i32,
}

impl Dial {
    fn new(position: i32, max_position: i32) -> Self {
        Dial {
            position,
            max_position,
            zeroed: 0,
        }
    }

    fn apply_rotation(&mut self, rotation: &Rotation) {
        self.zeroed += (rotation.clicks + self.position) / (self.max_position + 1);
        match rotation.direction {
            Direction::Left => {
                self.position -= rotation.clicks % (self.max_position + 1);
            }
            Direction::Right => {
                self.position += rotation.clicks % (self.max_position + 1);
            }
        }

        if self.position < 0 {
            self.position += self.max_position + 1;
        } else if self.position > self.max_position {
            self.position -= self.max_position + 1;
        }
        if self.position == 0 {
            self.zeroed -= 1;
        }
    }

    fn get_position(&self) -> i32 {
        self.position
    }

    fn past_zero(&self) -> i32 {
        self.zeroed
    }
}

impl From<&str> for Rotation {
    fn from(value: &str) -> Self {
        let (char, num) = value.split_at(1);
        let direction = Direction::from(char);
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
        if dial.get_position() == 0 {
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
    let f = File::open("../input/p1").expect("file not found");
    let mut reader = BufReader::new(f);

    let result = process(&mut reader, None);

    println!("part 1 result: {result}");

    let f2 = File::open("../input/p1").expect("file not found");
    let mut reader2 = BufReader::new(f2);
    let result2 = process(&mut reader2, Some(SECRET_METHOD));

    println!("part 2 result: {result2}");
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
        let mut reader = BufReader::new(input.as_bytes());
        assert_eq!(process(&mut reader, None), 3);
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
    fn test_part2_big_input() {
        let input = "R1000";
        let mut reader = BufReader::new(input.as_bytes());
        assert_eq!(process(&mut reader, Some(SECRET_METHOD)), 10);
    }
}
