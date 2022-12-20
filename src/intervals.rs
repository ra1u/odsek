use crate::interval::*;
use core::iter::Iterator;

pub trait Intervals {
    type Position;
    type Value;
    fn peek_head(&mut self) -> Option<Interval<Self::Position, Self::Value>>;
    fn forward(&mut self, pos: LeftT<Endpoint<Self::Position>>);

    /* extra metods */
    fn map<F>(self, fun: F) -> IntervalsMap<Self, Self::Position, F>
    where
        Self: Sized,
    {
        IntervalsMap {
            it: self,
            fun,
            pos: None,
        }
    }

    fn into_iter(self) -> IntervalsIntoIter<Self>
    where
        Self: Sized,
        Self::Position: Clone,
    {
        IntervalsIntoIter { it: self }
    }
}

pub struct IntervalsSingle<T, V> {
    v: Interval<T, V>,
    pos: Option<LeftT<Endpoint<T>>>,
}

impl<T, V> IntervalsSingle<T, V> {
    pub fn new(v: Interval<T, V>) -> Self {
        Self { v, pos: None }
    }
}

impl<T, V> Intervals for IntervalsSingle<T, V>
where
    T: Clone + PartialOrd,
    V: Copy,
{
    type Position = T;
    type Value = V;
    fn peek_head(&mut self) -> Option<Interval<T, V>> {
        let pos = self.pos.clone().unwrap_or(self.v.left());
        let left = if self.v.left() <= pos {
            pos
        } else {
            self.v.left()
        };
        if left <= self.v.right() {
            Some(Interval::new_lr(left, self.v.right(), self.v.value()))
        } else {
            None
        }
    }
    fn forward(&mut self, pos: LeftT<Endpoint<Self::Position>>) {
        assert!(self.pos.is_none() || (self.pos.clone().unwrap() <= pos));
        self.pos = Some(pos);
    }
}

pub struct IntervalsMap<It, T, F> {
    it: It,
    fun: F,
    pos: Option<LeftT<Endpoint<T>>>,
}

impl<It, T, F, Out> Intervals for IntervalsMap<It, T, F>
where
    It: Intervals<Position = T>,
    F: Fn(&It::Value) -> Out,
    T: Clone,
    It::Value: Copy,
{
    type Position = T;
    type Value = Out;
    fn peek_head(&mut self) -> Option<Interval<Self::Position, Self::Value>> {
        let v = self.it.peek_head()?;
        Some(Interval::new_lr(
            v.left(),
            v.right(),
            (self.fun)(&v.value()),
        ))
    }
    fn forward(&mut self, pos: LeftT<Endpoint<Self::Position>>) {
        self.it.forward(pos.clone());
        self.pos = Some(pos);
    }
}

pub struct IntervalsIntoIter<Itr> {
    it: Itr,
}

impl<V, T, It> Iterator for IntervalsIntoIter<It>
where
    It: Intervals<Position = T, Value = V>,
    T: Clone,
{
    type Item = Interval<T, V>;
    fn next(&mut self) -> Option<Self::Item> {
        let r = self.it.peek_head()?;
        self.it.forward(r.right().clone().into_left());
        Some(r)
    }
}

pub struct IntervalsFromIterator<Itr, T, V> {
    iter: Option<Itr>,
    cache: Option<Interval<T, V>>,
}

impl<Itr, T, V> IntervalsFromIterator<Itr, T, V> {
    pub fn new(it: Itr) -> IntervalsFromIterator<Itr, T, V>
    where
        Itr: Iterator<Item = Interval<T, V>>,
    {
        let r = IntervalsFromIterator {
            iter: Some(it),
            cache: None,
        };
        r
    }
}

impl<Itr, T, V> Intervals for IntervalsFromIterator<Itr, T, V>
where
    Itr: Iterator<Item = Interval<T, V>>,
    T: Clone + PartialOrd,
    V: Copy,
{
    type Position = T;
    type Value = V;
    fn peek_head(&mut self) -> Option<Interval<Self::Position, Self::Value>> {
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
    fn forward(&mut self, pos: LeftT<Endpoint<Self::Position>>) {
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
            if let Some(ref  mut iter) = self.iter {
                self.cache = iter.next();
                if self.cache.is_none() {
                    self.iter = None;
                    return;
                }
            }
            else {
                return;
            }
        }
    }
}
