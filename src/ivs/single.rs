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
