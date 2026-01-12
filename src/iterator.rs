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
