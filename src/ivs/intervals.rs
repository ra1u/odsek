use crate::interval::*;

pub trait Intervals {
    type Endpoint;
    type Value;

    fn head(
        &mut self,
        _: Option<LeftT<Self::Endpoint>>,
    ) -> Option<Interval<Self::Endpoint, Self::Value>>;
}
pub struct IntervalsWrap<W> {
    pub wrap: W,
}

impl<W> IntervalsWrap<W> {
    pub fn new(wrap: W) -> IntervalsWrap<W> {
        IntervalsWrap { wrap }
    }

    pub fn unwrap(self) -> W {
        self.wrap
    }
}

impl<W> Intervals for IntervalsWrap<W>
where
    W: Intervals,
{
    type Endpoint = W::Endpoint;
    type Value = W::Value;


    fn head(
        &mut self,
        pos: Option<LeftT<Self::Endpoint>>,
    ) -> Option<Interval<Self::Endpoint, Self::Value>> {
        self.wrap.head(pos)
    }
}
