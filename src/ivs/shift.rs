use core::ops::Add;
use core::ops::Sub;

use crate::interval::*;
use crate::intervals::*;

pub struct IntervalShift<Is, Ev> {
    intervals: Is,
    offset: Ev,
}

impl<Is, Ev> IntervalShift<Is, Ev> {
    pub fn new(intervals: Is, offset: Ev) -> Self {
        IntervalShift { intervals, offset }
    }
}

impl<Is, Ev> Intervals for IntervalShift<Is, Ev>
where
    Is: Intervals,
    Is::Endpoint: EndpointMap<EndpointValue = Ev> + Clone,
    Ev: Add<Output = Ev> + Sub<Output = Ev> + Clone,
    Is::Value: Copy,
{
    type Endpoint = Is::Endpoint;
    type Value = Is::Value;
    fn head(
        &mut self,
        pos: Option<LeftT<Self::Endpoint>>,
    ) -> Option<Interval<Self::Endpoint, Self::Value>> {
        let p = pos.map(|e| e.map_endpoint(|v| v - self.offset.clone()));
        let r = self.intervals.head(p);

        r.map(|it| {
            let a = it.left().map_endpoint(|v| v + self.offset.clone());
            let b = it.right().map_endpoint(|v| v + self.offset.clone());
            let val = it.value();
            Interval::new_lr(a, b, val)
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::EndpointOC;
    use crate::Interval;
    use crate::IntervalShift;
    use crate::Intervals;
    use crate::IntervalsSingle;

    #[test]
    fn shift_test() {
        let i = Interval::new(EndpointOC::Closed(1), EndpointOC::Open(4), ());
        let is = IntervalsSingle::new(i);
        let mut ism = IntervalShift::new(is, 5);

        let a = ism.head(None);
        let expected = Interval::new(EndpointOC::Closed(6), EndpointOC::Open(9), ());
        println!("{:?}", a);
        assert!(a == Some(expected));

        let a = ism.head(Some(crate::LeftT::Left(EndpointOC::Closed(8))));
        let expected = Interval::new(EndpointOC::Closed(8), EndpointOC::Open(9), ());
        println!("{:?}", a);
        assert!(a == Some(expected));

        let a = ism.head(Some(crate::LeftT::Left(EndpointOC::Closed(9))));
        let expected = None;
        println!("{:?}", a);
        assert!(a == expected);
    }
}
