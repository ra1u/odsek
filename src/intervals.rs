use crate::interval::*;

pub trait Intervals {
    type Endpoint;
    type Value;
    fn peek_head(&mut self) -> Option<Interval<Self::Endpoint, Self::Value>>;
    fn forward(&mut self, pos: LeftT<Self::Endpoint>);

    fn head(
        &mut self,
        _: Option<LeftT<Self::Endpoint>>,
    ) -> Option<Interval<Self::Endpoint, Self::Value>> {
        None
    }
}
