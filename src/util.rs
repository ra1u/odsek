/*

use crate::interval::*;
use crate::intervals::*;
use core::unimplemented;

pub struct IntervalsFromArray<'a, T, V> {
    pos: usize,
    array: &'a [Interval<T, V>],
}

impl<'a, T, V> IntervalsFromArray<'a, T, V> {
    pub fn new(array: &'a [Interval<T, V>]) -> Self {
        Self { pos: 0, array }
    }
}

impl<'a, T, V> Intervals for IntervalsFromArray<'a, T, V>
where
    T: Clone + Ord,
{
    type Position = T;
    type Value = &'a V;

    fn peek_head(&mut self) -> Option<Interval<Self::Position, Self::Value>> {
        if self.pos < self.array.len() {
            let a = self.array[self.pos].ref_val();
            self.pos += 1;
            Some(a)
        } else {
            None
        }
    }

    fn forward(&mut self, _pos: LeftT<Endpoint<Self::Position>>) {
        unimplemented!()
    }
}

#[cfg(test)]
mod tests {
    //use core::println;
    //use core::option::Option;
    use crate::{Endpoint, Interval, Intervals, IntervalsFromArray};

    #[test]
    fn test() {
        let a = Interval::new(Endpoint::Closed(1), Endpoint::Closed(2), 3);
        let arr = [a];
        let ia = IntervalsFromArray::new(&arr);
        for i in ia.into_iter() {
            let x = i.left().endpoint().closed();
            let y = i.right().endpoint().closed();
            let v = i.value();
            assert_eq!(x.unwrap(), 1);
            assert_eq!(y.unwrap(), 2);
            assert_eq!(v, &3);
            break;
        }
    }
}

*/