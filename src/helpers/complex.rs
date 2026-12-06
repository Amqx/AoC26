use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ComplexNum(pub f64, pub f64);

impl Sub for ComplexNum {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        ComplexNum(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl Add for ComplexNum {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        ComplexNum(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Mul for ComplexNum {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        ComplexNum(
            self.0 * rhs.0 - self.1 * rhs.1,
            self.0 * rhs.1 + self.1 * rhs.0,
        )
    }
}

impl Div for ComplexNum {
    type Output = Self;

    #[inline]
    fn div(self, rhs: Self) -> Self::Output {
        let d = rhs.0 * rhs.0 + rhs.1 * rhs.1;
        ComplexNum(
            (self.0 * rhs.0 + self.1 * rhs.1) / d,
            (self.1 * rhs.0 - self.0 * rhs.1) / d,
        )
    }
}

impl From<(i32, i32)> for ComplexNum {
    #[inline]
    fn from((re, im): (i32, i32)) -> Self {
        ComplexNum(re as f64, im as f64)
    }
}
