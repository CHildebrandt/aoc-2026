use std::{
    hash::Hash,
    ops::{Add, AddAssign, Sub, SubAssign},
    range::{Range, RangeInclusive},
};

use num::traits::SaturatingSub;

#[derive(Debug)]
pub struct Interval<T> {
    inner: RangeInclusive<T>,
}

impl<T: Clone> Clone for Interval<T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<T: PartialEq> PartialEq for Interval<T> {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl<T: Eq> Eq for Interval<T> {}

impl<T: Hash> Hash for Interval<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.inner.hash(state);
    }
}

impl<T: PartialOrd> PartialOrd for Interval<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match self.inner.start.partial_cmp(&other.inner.start) {
            Some(core::cmp::Ordering::Equal) => {}
            ord => return ord,
        }
        self.inner.last.partial_cmp(&other.inner.last)
    }
}

impl<T: Ord> Ord for Interval<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.inner.start.cmp(&other.inner.start) {
            core::cmp::Ordering::Equal => {}
            ord => return ord,
        }
        self.inner.last.cmp(&other.inner.last)
    }
}

impl<T: num::Integer> Interval<T> {
    pub fn new(start: T, last: T) -> Self {
        debug_assert!(start <= last);
        Self {
            inner: RangeInclusive { start, last },
        }
    }

    pub fn from_range(range: RangeInclusive<T>) -> Self {
        Self { inner: range }
    }

    pub fn start(&self) -> &T {
        &self.inner.start
    }

    pub fn last(&self) -> &T {
        &self.inner.last
    }

    pub fn intersects(&self, other: &Self) -> bool {
        use std::cmp::Ordering;

        match self.start().cmp(&other.start()) {
            Ordering::Less => match self.last().cmp(&other.last()) {
                Ordering::Less => false,
                Ordering::Equal => true,
                Ordering::Greater => true,
            },
            Ordering::Equal => true,
            Ordering::Greater => match other.last().cmp(&self.start()) {
                Ordering::Less => false,
                Ordering::Equal => true,
                Ordering::Greater => true,
            },
        }
    }

    pub fn contains(&self, other: &Self) -> bool {
        match self.start().cmp(&other.start()) {
            std::cmp::Ordering::Greater => false,
            _ => match self.last().cmp(&other.last()) {
                std::cmp::Ordering::Less => false,
                _ => true,
            },
        }
    }
}

impl<T: num::Integer> From<Range<T>> for Interval<T> {
    fn from(value: Range<T>) -> Self {
        Self {
            inner: RangeInclusive {
                start: value.start,
                last: value.end + T::one(),
            },
        }
    }
}

impl<T: num::Integer> From<RangeInclusive<T>> for Interval<T> {
    fn from(value: RangeInclusive<T>) -> Self {
        Self { inner: value }
    }
}

impl<T: num::Integer + Copy> Interval<T> {
    pub fn merge(&self, other: &Self) -> Option<Self> {
        if self.intersects(other) {
            Some(Self {
                inner: RangeInclusive {
                    start: self.inner.start.min(other.inner.start),
                    last: self.inner.last.max(other.inner.last),
                },
            })
        } else {
            None
        }
    }

    pub fn shift_forward(&self, rhs: T) -> Self {
        Self::new(self.inner.start + rhs, self.inner.last + rhs)
    }

    pub fn shift_back(&self, rhs: T) -> Self {
        Self::new(self.inner.start - rhs, self.inner.last - rhs)
    }

    pub fn shift_back_rhs(&self, lhs: T) -> Self {
        Self::new(lhs - self.inner.last, lhs - self.inner.start)
    }
}

impl<T: num::Integer + Copy> Copy for Interval<T> {}

impl Interval<usize> {
    pub fn len(&self) -> usize {
        self.inner.last - self.inner.start
    }
}
impl Interval<isize> {
    pub fn len(&self) -> usize {
        (self.inner.last - self.inner.start) as usize
    }
}

#[cfg(test)]
#[test]
fn test_undo_subtraction() {
    let original = Interval::new(-500, 300);
    let subtracted = original.shift_back_rhs(-60);
    let naive_add_back = subtracted.shift_forward(-60);
    assert_ne!(original, naive_add_back);
    let correct_add_back = subtracted.shift_back_rhs(-60);
    assert_eq!(original, correct_add_back);
}

impl<T: num::Integer + AddAssign + Copy> Interval<T> {
    pub fn shift_add(&mut self, amount: T) {
        self.inner.start += amount;
        self.inner.last += amount;
    }
}

impl<T: num::Integer + Sub + Copy> Interval<T> {
    pub fn shift_sub_lhs(&mut self, rhs: T) {
        self.inner.start = self.inner.start - rhs;
        self.inner.last = self.inner.last - rhs;
    }

    pub fn shift_sub_rhs(&mut self, lhs: T) {
        self.inner.start = lhs - self.inner.start;
        self.inner.last = lhs - self.inner.last;
    }
}

impl<T: num::Integer> Add for Interval<T> {
    type Output = Interval<T>;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(
            self.inner.start + rhs.inner.start,
            self.inner.last + rhs.inner.last,
        )
    }
}

impl<T: num::Integer + Copy> Add<T> for Interval<T> {
    type Output = Interval<T>;

    fn add(self, rhs: T) -> Self::Output {
        Self::new(self.inner.start + rhs, self.inner.last + rhs)
    }
}

impl<T: num::Integer + Copy> AddAssign<T> for Interval<T> {
    fn add_assign(&mut self, rhs: T) {
        self.inner.start = self.inner.start + rhs;
        self.inner.last = self.inner.last + rhs;
    }
}

impl<T: num::Integer + Copy> Sub<T> for Interval<T> {
    type Output = Interval<T>;

    fn sub(self, rhs: T) -> Self::Output {
        Self::new(self.inner.start - rhs, self.inner.last - rhs)
    }
}

impl<T: num::Integer + Copy> SubAssign<T> for Interval<T> {
    fn sub_assign(&mut self, rhs: T) {
        self.inner.start = self.inner.start - rhs;
        self.inner.last = self.inner.last - rhs;
    }
}

pub struct IntervalIter<'a, T: num::Integer + Clone> {
    interval: &'a Interval<T>,
    curr: T,
}

impl<'a, T: num::Integer + Clone> Iterator for IntervalIter<'a, T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.curr <= self.interval.inner.last {
            let x = Some(self.curr.clone());
            self.curr = self.curr.clone() + T::one();
            x
        } else {
            None
        }
    }
}

pub fn merge_intervals<T: num::Integer + Clone + SaturatingSub>(
    mut intervals: Vec<Interval<T>>,
) -> Vec<Interval<T>> {
    if intervals.is_empty() {
        return intervals;
    }
    intervals.sort_unstable();
    let mut merged = Vec::with_capacity(intervals.len());
    let mut current = intervals[0].clone();

    for interval in intervals.into_iter().skip(1) {
        if interval.inner.start.saturating_sub(&T::one()) <= current.inner.last {
            current.inner.last = current.inner.last.max(interval.inner.last);
        } else {
            merged.push(current);
            current = interval;
        }
    }
    merged.push(current);
    merged
}
