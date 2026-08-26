use std::ops::{Add, Div, Mul, Rem, Sub};

pub trait Number:
    Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + Sized
    + Copy
    + PartialOrd
    + Default
    + std::fmt::Debug
{
    fn zero() -> Self;
    fn is_positive(&self) -> bool {
        self > &Self::zero()
    }
}

impl Number for f64 {
    fn zero() -> Self {
        0.0
    }
}
impl Number for f32 {
    fn zero() -> Self {
        0.0
    }
}
impl Number for u64 {
    fn zero() -> Self {
        0
    }
}
impl Number for u32 {
    fn zero() -> Self {
        0
    }
}
impl Number for usize {
    fn zero() -> Self {
        0
    }
}
impl Number for i64 {
    fn zero() -> Self {
        0
    }
}
impl Number for i32 {
    fn zero() -> Self {
        0
    }
}

pub struct Triangle<T: Number> {
    sides: [T; 3],
}

impl<T: Number> Triangle<T> {
    pub fn build(sides: [T; 3]) -> Option<Self> {
        let valid = sides.iter().all(|s| s.is_positive())
            && sides[0] + sides[1] >= sides[2]
            && sides[1] + sides[2] >= sides[0]
            && sides[2] + sides[0] >= sides[1];

        if valid {
            Some(Self { sides })
        } else {
            None
        }
    }

    pub fn is_equilateral(&self) -> bool {
        self.sides[0] == self.sides[1] && self.sides[1] == self.sides[2]
    }

    pub fn is_scalene(&self) -> bool {
        !self.is_isosceles()
    }

    pub fn is_isosceles(&self) -> bool {
        self.sides[0] == self.sides[1]
            || self.sides[1] == self.sides[2]
            || self.sides[0] == self.sides[2]
    }
}
