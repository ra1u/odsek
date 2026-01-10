use crate::interval::*;
use core::iter::Iterator;

pub trait Intervals {
    type Endpoint;
    type Value;
    fn peek_head(&mut self) -> Option<Interval<Self::Endpoint, Self::Value>>;
    fn forward(&mut self, pos: LeftT<Self::Endpoint>);

    /* extra metods */
    fn map<F>(self, fun: F) -> IntervalsMap<Self, Self::Endpoint, F>
    where
        Self: Sized,
    {
        IntervalsMap {
            it: self,
            fun,
            pos: None,
        }
    }

}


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

pub struct IntervalsSingle<E, V> {
    v: Interval<E, V>,
    pos: Option<LeftT<E>>,
}

impl<E, V> IntervalsSingle<E, V> {
    pub fn new(v: Interval<E, V>) -> Self {
        Self { v, pos: None }
    }
}

impl<E, V> Intervals for IntervalsSingle<E, V>
where
    E: Clone,
    LeftT<E>: PartialOrd<LeftT<E>>,
    LeftT<E>: PartialOrd<RightT<E>>,
    V: Copy,
{
    type Endpoint = E;
    type Value = V;
    fn peek_head(&mut self) -> Option<Interval<E, V>> {
        let pos = self.pos.clone().unwrap_or(self.v.left());
        let v_left = self.v.left();
        let left = if v_left <= pos { pos } else { self.v.left() };
        if left <= self.v.right() {
            Some(Interval::new_lr(left, self.v.right(), self.v.value()))
        } else {
            None
        }
    }
    fn forward(&mut self, pos: LeftT<E>) {
        assert!(self.pos.is_none() || (self.pos.clone().unwrap() <= pos));
        self.pos = Some(pos);
    }
}

pub struct IntervalsMap<It, E, F> {
    it: It,
    fun: F,
    pos: Option<LeftT<E>>,
}

impl<It, E, F, Out> Intervals for IntervalsMap<It, E, F>
where
    It: Intervals<Endpoint = E>,
    F: Fn(&It::Value) -> Out,
    E: Clone,
    It::Value: Copy,
{
    type Endpoint = E;
    type Value = Out;
    fn peek_head(&mut self) -> Option<Interval<E, Out>> {
        let v = self.it.peek_head()?;
        Some(Interval::new_lr(
            v.left(),
            v.right(),
            (self.fun)(&v.value()),
        ))
    }
    fn forward(&mut self, pos: LeftT<E>) {
        self.it.forward(pos.clone());
        self.pos = Some(pos);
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
