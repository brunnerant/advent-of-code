use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};

pub struct Row<T: Default> {
    elems: Vec<(usize, T)>,
}

impl<T: Default + Add<Output = T> + Copy> AddAssign<T> for Row<T> {
    fn add_assign(&mut self, rhs: T) {
        for (_, v) in self.elems.iter_mut() {
            *v = *v + rhs;
        }
    }
}

impl<T: Default + Sub<Output = T> + Copy> SubAssign<T> for Row<T> {
    fn sub_assign(&mut self, rhs: T) {
        for (_, v) in self.elems.iter_mut() {
            *v = *v - rhs;
        }
    }
}

impl<T: Default + Mul<Output = T> + Copy> MulAssign<T> for Row<T> {
    fn mul_assign(&mut self, rhs: T) {
        for (_, v) in self.elems.iter_mut() {
            *v = *v * rhs;
        }
    }
}

impl<T: Default + Div<Output = T> + Copy> DivAssign<T> for Row<T> {
    fn div_assign(&mut self, rhs: T) {
        for (_, v) in self.elems.iter_mut() {
            *v = *v / rhs;
        }
    }
}

pub struct Zip<'a, T: Default + PartialEq, Z: Fn(&T, &T) -> T> {
    elems1: &'a [(usize, T)],
    elems2: &'a [(usize, T)],
    zip: Z,
}

impl<T: Default + PartialEq> Row<T> {
    pub fn new(mut elems: Vec<(usize, T)>) -> Self {
        elems.sort_unstable_by_key(|&(i, _)| i);
        Self { elems }
    }

    pub fn zip<'a, Z: Fn(&T, &T) -> T>(&'a self, other: &'a Row<T>, zip: Z) -> Zip<'a, T, Z> {
        Zip {
            elems1: &self.elems,
            elems2: &other.elems,
            zip,
        }
    }
}

impl<'a, T: Default + PartialEq, Z: Fn(&T, &T) -> T> Iterator for Zip<'a, T, Z> {
    type Item = (usize, T);

    fn next(&mut self) -> Option<Self::Item> {
        fn pop_first<'a, T>(slice: &mut &'a [(usize, T)]) -> &'a T {
            let (head, tail) = unsafe { slice.split_at_unchecked(1) };
            *slice = tail;
            &head[0].1
        }

        loop {
            let (idx, l, r) = match (self.elems1.first(), self.elems2.first()) {
                (None, None) => return None,
                (None, Some(&(idx, _))) => (idx, false, true),
                (Some(&(idx, _)), None) => (idx, true, false),
                (Some(&(l, _)), Some(&(r, _))) if l < r => (l, true, false),
                (Some(&(l, _)), Some(&(r, _))) if r < l => (r, false, true),
                (Some(&(idx, _)), Some(_)) => (idx, true, true),
            };
            let d = Default::default();
            let l = if l { pop_first(&mut self.elems1) } else { &d };
            let r = if r { pop_first(&mut self.elems2) } else { &d };
            let result = (self.zip)(l, r);
            if result != d {
                return Some((idx, result));
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.elems1.len() + self.elems2.len()))
    }
}

impl<'a, T: Default + PartialEq, Z: Fn(&T, &T) -> T> Zip<'a, T, Z> {
    pub fn to_row(self) -> Row<T> {
        Row {
            elems: self.collect(),
        }
    }
}

pub struct Mat<T: Copy + Default + PartialEq> {
    rows: Vec<Row<T>>,
}

impl<T: Copy + Default + PartialEq> Mat<T> {
    pub fn from_rows(rows: Vec<Row<T>>) -> Self {
        Self { rows }
    }

    pub fn mul(&mut self, row: usize, coeff: T)
    where
        T: Mul<Output = T>,
    {
        for (_, v) in self.rows[row].elems.iter_mut() {
            *v = *v * coeff;
        }
    }

    pub fn add_assign_mul(&mut self, row1: usize, coeff1: T, row2: usize, coeff2: T)
    where
        T: Add<Output = T> + Mul<Output = T>,
    {
        self.rows[row1] = self.rows[row1]
            .zip(&self.rows[row2], |&a, &b| coeff1 * a + coeff2 * b)
            .to_row()
    }
}

pub trait InvertOps
where
    Self: Sized + Default + Copy + Div<Output = Self>,
{
    /// The greatest number that divides all the numbers without any rounding and that makes
    /// the first one the smallest positive number possible.
    /// For floating points, this is equal to the first number.
    /// For integers, it is the absolute value of their gcd.
    fn greatest_divisor(first: Self, other: impl IntoIterator<Item = Self>) -> Self;

    /// Given a and b, returns coefficients x and y such that ax + by = 0
    fn cancel_coeffs(a: Self, b: Self) -> (Self, Self);

    /// Reduces the row so that its leading coeff is the smallest positive number possible
    fn reduce_row(row: &mut Row<Self>) {
        if row.elems.is_empty() {
            return;
        }
        let g = Self::greatest_divisor(row.elems[0].1, row.elems.iter().skip(1).map(|(_, c)| *c));
        *row /= g;
    }
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl InvertOps for isize {
    fn greatest_divisor(first: Self, other: impl IntoIterator<Item = Self>) -> Self {
        let mut g = first.unsigned_abs();
        for n in other {
            g = gcd(g, n.unsigned_abs());
        }
        g as isize * first.signum()
    }

    fn cancel_coeffs(a: Self, b: Self) -> (Self, Self) {
        let g = gcd(a.unsigned_abs(), b.unsigned_abs()) as isize;
        (b / g, -a / g)
    }
}

impl<T: Copy + Default + PartialEq + Div + InvertOps> Mat<T> {
    pub fn row_reduce(&mut self) {
        let mut pivots = Vec::new(); // the column indices where the pivots are
        loop {
            let first_row = pivots.len();
            let Some((next_pivot, _)) = self
                .rows
                .iter()
                .enumerate()
                .skip(first_row)
                .filter(|(_, r)| !r.elems.is_empty())
                .min_by_key(|(_, r)| r.elems[0].0)
            else {
                break; // the remaining rows are empty
            };

            pivots.push(next_pivot);
            self.rows.swap(first_row, next_pivot);
            T::reduce_row(&mut self.rows[first_row]);
            let zero = T::default();
            for row in self.rows[first_row..].iter_mut().skip(1) {
                if row.elems.first().is_none_or(|(idx, _)|)
                T::reduce_row(row);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::mat::Row;

    #[test]
    fn test_zip() {
        let row1 = Row::new(vec![(0, 1), (2, -1), (4, 1)]);
        let row2 = Row::new(vec![(1, 1), (2, 1), (4, 1)]);
        assert_eq!(
            row1.zip(&row2, |a, b| a + b).to_row().elems,
            vec![(0, 1), (1, 1), (4, 2)]
        );
        assert_eq!(
            row1.zip(&row2, |a, b| a * b).to_row().elems,
            vec![(2, -1), (4, 1)]
        );
    }
}
