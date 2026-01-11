use crate::interval::*;
use crate::intervals::*;

pub struct IntervalsCache<Is, E, V> {
    is: Is,
    pos: Option<LeftT<E>>,
    value: Option<Interval<E, V>>,
}

impl<Is, E, V> Intervals for IntervalsCache<Is, E, V>
where
    Is: Intervals<Endpoint = E, Value = V>,
{
    type Endpoint = E;
    type Value = V;

    fn peek_head(&mut self) -> Option<Interval<Self::Endpoint, Self::Value>> {
        //self.head(self.pos)
        None
    }

    fn forward(&mut self, pos: LeftT<Self::Endpoint>) {}

    fn head(
        &mut self,
        _: Option<LeftT<Self::Endpoint>>,
    ) -> Option<Interval<Self::Endpoint, Self::Value>> {
        None
    }
}
