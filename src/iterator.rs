use crate::interval::*;
use crate::Intervals;

pub trait IntoIntervals: Sized {
    fn into_iter(self) -> IntervalsIntoIter<Self>;
}

impl<I> IntoIntervals for I
where
    I: Intervals + Sized,
    I::Endpoint: Clone + EndpointToggle,
{
    fn into_iter(self) -> IntervalsIntoIter<Self> {
        IntervalsIntoIter { it: self }
    }
}

pub struct IntervalsIntoIter<Itr> {
    it: Itr,
}

impl<V, E, It> Iterator for IntervalsIntoIter<It>
where
    It: Intervals<Endpoint = E, Value = V>,
    E: Clone + EndpointToggle,
{
    type Item = Interval<E, V>;
    fn next(&mut self) -> Option<Self::Item> {
        let r = self.it.peek_head()?;
        self.it.forward(r.right().into_left());
        Some(r)
    }
}

pub struct IntervalsFromIterator<Itr, E, V> {
    iter: Option<Itr>,
    cache: Option<Interval<E, V>>,
}

impl<Itr, E, V> IntervalsFromIterator<Itr, E, V> {
    pub fn new(it: Itr) -> IntervalsFromIterator<Itr, E, V>
    where
        Itr: Iterator<Item = Interval<E, V>>,
    {
        IntervalsFromIterator {
            iter: Some(it),
            cache: None,
        }
    }
}

impl<Itr, E, V> Intervals for IntervalsFromIterator<Itr, E, V>
where
    Itr: Iterator<Item = Interval<E, V>>,
    E: Clone,
    LeftT<E>: PartialOrd<RightT<E>>,
    LeftT<E>: PartialOrd<LeftT<E>>,
    V: Copy,
{
    type Endpoint = E;
    type Value = V;
    fn peek_head(&mut self) -> Option<Interval<E, V>> {
        if self.cache.is_none() {
            if let Some(ref mut iter) = self.iter {
                self.cache = iter.next();
                if self.cache.is_none() {
                    self.iter = None;
                }
            }
        }
        self.cache.clone()
    }
    fn forward(&mut self, pos: LeftT<E>) {
        loop {
            // check if in cache
            if let Some(ref mut cache) = self.cache {
                if pos <= cache.right() {
                    if cache.left() < pos {
                        cache.left_endpoint = pos;
                    }
                    return;
                }
            }
            // pop from iterator
            if let Some(ref mut iter) = self.iter {
                self.cache = iter.next();
                if self.cache.is_none() {
                    self.iter = None;
                    return;
                }
            } else {
                return;
            }
        }
    }
}
