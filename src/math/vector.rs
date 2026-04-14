use num_traits;
use std::ops;

trait Crossable {
    fn cross(&self, rhs: &Self) -> Self;
}

trait Metrical {
    fn sqrt(self) -> Self;
}

trait VectorLike<T: ArithNum> {
    fn dot(&self, rhs: &Self) -> T;
    fn norm_sq(&self) -> T;
}

trait VectorFloat<T: ArithNum + Metrical> {
    fn norm(&self) -> T;
}

pub trait ArithNum: Copy + num_traits::Num {}
impl<T> ArithNum for T where T: Copy + num_traits::Num {}

#[derive(Debug)]
pub struct Vector<T: ArithNum, const N: usize>([T; N]);

impl Metrical for f64 {
    fn sqrt(self) -> Self {
        f64::sqrt(self)
    }
}

impl Metrical for f32 {
    fn sqrt(self) -> Self {
        f32::sqrt(self)
    }
}

impl<T: ArithNum + Default, const N: usize> ops::Add for Vector<T, N> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let mut out = [T::default(); N];
        for i in 0..N {
            out[i] = self.0[i] + rhs.0[i];
        }
        Self(out)
    }
}

impl<T: ArithNum + Default, const N: usize> ops::Sub for Vector<T, N> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        let mut out = [T::default(); N];
        for i in 0..N {
            out[i] = self.0[i] - rhs.0[i];
        }
        Self(out)
    }
}

impl<T: ArithNum + Default, const N: usize> ops::Mul for Vector<T, N> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let mut out = [T::default(); N];
        for i in 0..N {
            out[i] = self.0[i] * rhs.0[i];
        }
        Self(out)
    }
}

impl<T: ArithNum + Default, const N: usize> ops::Mul<T> for Vector<T, N> {
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        let mut out = [T::default(); N];
        for i in 0..N {
            out[i] = self.0[i] * rhs;
        }
        Self(out)
    }
}

impl<T: ArithNum + Default, const N: usize> ops::Div for Vector<T, N> {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        let mut out = [T::default(); N];
        for i in 0..N {
            out[i] = self.0[i] / rhs.0[i];
        }
        Self(out)
    }
}

impl<T: ArithNum + Default, const N: usize> ops::Div<T> for Vector<T, N> {
    type Output = Self;

    fn div(self, rhs: T) -> Self::Output {
        let mut out = [T::default(); N];
        for i in 0..N {
            out[i] = self.0[i] / rhs;
        }
        Self(out)
    }
}

impl<T: ArithNum + Default, const N: usize> PartialEq for Vector<T, N> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T: ArithNum + Default> Crossable for Vector<T, 3> {
    fn cross(&self, rhs: &Self) -> Self {
        Self([
            self.0[1] * rhs.0[2] - self.0[2] * rhs.0[1],
            self.0[2] * rhs.0[0] - self.0[0] * rhs.0[2],
            self.0[0] * rhs.0[1] - self.0[1] * rhs.0[0],
        ])
    }
}

impl<T: ArithNum + Default, const N: usize> VectorLike<T> for Vector<T, N> {
    fn dot(&self, rhs: &Self) -> T {
        self.0
            .iter()
            .zip(rhs.0.iter())
            .fold(T::default(), |acc, (x, y)| acc + *x * *y)
    }

    fn norm_sq(&self) -> T {
        self.0.iter().fold(T::default(), |acc, x| acc + *x * *x)
    }
}

impl<T: ArithNum + Metrical + Default, const N: usize> VectorFloat<T> for Vector<T, N> {
    fn norm(&self) -> T {
        self.0
            .iter()
            .fold(T::default(), |acc, x| acc + *x * *x)
            .sqrt()
    }
}

#[cfg(test)]
mod tests {
    use num_traits::abs;

    use super::*;

    #[test]
    fn mult_scalar() {
        let a = Vector([1, 2, 3]);
        let b = a * 2;
        let c = Vector([2, 4, 6]);
        assert_eq!(b, c);
    }

    #[test]
    fn cross_prod_simple() {
        let a = Vector([3, 11, 7]);
        let b = Vector([4, 5, 6]);
        let c = a.cross(&b);
        let d = Vector([31, 10, -29]);
        assert_eq!(c, d);
    }

    #[test]
    fn cross_prod_collinear() {
        let a = Vector([3, 11, 7]);
        let b = Vector([3, 11, 7]);
        let c = a.cross(&b);
        let d = Vector([0, 0, 0]);
        assert_eq!(c, d);
    }

    #[test]
    fn dot_simple() {
        let a = Vector([3, 11, 7, -5]);
        let b = Vector([4, 5, 6, 2]);
        let c = a.dot(&b);
        let d = 99;
        assert_eq!(c, d);
    }

    #[test]
    fn dot_orthogonal() {
        let a = Vector([4, 0, 3, 0]);
        let b = Vector([0, 5, 0, 2]);
        let c = a.dot(&b);
        let d = 0;
        assert_eq!(c, d);
    }

    #[test]
    fn norm_float() {
        let v = Vector([2.0, -1.0, 5.0, 4.0]);
        let len = v.norm();
        let res = (4.0 + 1.0 + 25.0 + 16.0).sqrt();
        let epsilon = 1e-6;
        assert!(abs(len - res) <= epsilon)
    }
}
