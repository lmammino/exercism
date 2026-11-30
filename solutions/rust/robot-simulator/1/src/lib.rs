// The code below is a stub. Just enough to satisfy the compiler.
// In order to pass the tests you can add-to or change any of this code.

#[derive(PartialEq, Eq, Debug, Clone)]
pub struct DeltaPos {
    dx: i32,
    dy: i32,
}

#[derive(PartialEq, Eq, Debug, Clone)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub fn turn_right(&self) -> Direction {
        match &self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }

    pub fn turn_left(&self) -> Direction {
        match &self {
            Direction::North => Direction::West,
            Direction::West => Direction::South,
            Direction::South => Direction::East,
            Direction::East => Direction::North,
        }
    }

    pub fn advance(&self) -> DeltaPos {
        match &self {
            Direction::North => DeltaPos { dx: 0, dy: 1 },
            Direction::East => DeltaPos { dx: 1, dy: 0 },
            Direction::South => DeltaPos { dx: 0, dy: -1 },
            Direction::West => DeltaPos { dx: -1, dy: 0 },
        }
    }
}

#[derive(Clone, Debug)]
pub struct Robot {
    x: i32,
    y: i32,
    direction: Direction,
}

impl Robot {
    pub fn new(x: i32, y: i32, d: Direction) -> Self {
        Robot { x, y, direction: d }
    }

    #[must_use]
    pub fn turn_right(self) -> Self {
        Self {
            x: self.x,
            y: self.y,
            direction: self.direction.turn_right(),
        }
    }

    #[must_use]
    pub fn turn_left(self) -> Self {
        Self {
            x: self.x,
            y: self.y,
            direction: self.direction.turn_left(),
        }
    }

    #[must_use]
    pub fn advance(self) -> Self {
        let d = self.direction.advance();
        Self {
            x: self.x + d.dx,
            y: self.y + d.dy,
            direction: self.direction,
        }
    }

    #[must_use]
    pub fn instructions(self, instructions: &str) -> Self {
        let mut next_state = self.clone();
        for c in instructions.chars() {
            next_state = match c {
                'R' => next_state.turn_right(),
                'L' => next_state.turn_left(),
                'A' => next_state.advance(),
                c => {
                    panic!("Invalid instruction {}", c)
                }
            }
        }

        next_state
    }

    pub fn position(&self) -> (i32, i32) {
        (self.x, self.y)
    }

    pub fn direction(&self) -> &Direction {
        &self.direction
    }
}
