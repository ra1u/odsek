
use crate::{Intervals, interval::*};
 

pub struct IntervalsFromArray<'a, E, V> {
    pos: usize,
    array: &'a [Interval<E, V>],
}

impl<'a, E, V> IntervalsFromArray<'a, E, V> {
    pub fn new(array: &'a [Interval<E, V>]) -> Self {
        Self { pos: 0, array }
    }
}

impl<'a, E, V> Intervals for IntervalsFromArray<'a, E, V>
where
    E: Clone,
    LeftT<E>: PartialOrd<RightT<E>>,
{
    type Endpoint = E;
    type Value = &'a V;

    fn peek_head(&mut self) -> Option<Interval<Self::Endpoint, Self::Value>> {
        if self.pos < self.array.len() {
            let a = self.array[self.pos].ref_val();
            Some(a)
        } else {
            None
        }
    }

    fn forward(&mut self, _pos: LeftT<E>) {
        let mut head = self.pos;
        let mut n = self.array.len() - self.pos;
        self.pos = self.array.len();
        while n > 0 {
            let step = n / 2;
            let p = head + step;
            if _pos <= self.array[p].right() {
                self.pos = p;
                n = step;
            } else {
                head = p + 1;
                n -= step + 1;
            }
        }
    }
}
