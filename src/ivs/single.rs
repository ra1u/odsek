use crate::{Interval, Intervals, LeftT, RightT};

/////////////////////
pub struct IntervalsSingle<E, V> {
    v: Interval<E, V>,
    pos: Option<LeftT<E>>, // todo: remove!!!!
}

impl<E, V> IntervalsSingle<E, V> {
    pub fn new(v: Interval<E, V>) -> Self {
        Self { v, pos: None }
    }
}

impl<E, V> Intervals for IntervalsSingle<E, V>
where
    E: Clone,
    LeftT<E>: Ord,
    LeftT<E>: PartialOrd<LeftT<E>>,
    LeftT<E>: PartialOrd<RightT<E>>,
    V: Copy,
{
    type Endpoint = E;
    type Value = V;

    fn head(
        &mut self,
        pos: Option<LeftT<Self::Endpoint>>,
    ) -> Option<Interval<Self::Endpoint, Self::Value>> {
        match pos {
            Some(p) => {
                if p <= self.v.right() {
                    let r = Interval::new_lr(
                        self.v.left().max(p),
                        self.v.right(),
                        self.v.value().clone(),
                    );
                    Some(r)
                } else {
                    None
                }
            }
            None => Some(self.v.clone()),
        }
    }
}
