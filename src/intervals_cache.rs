use crate::interval::*;
use crate::intervals::*;

pub struct IntervalsCache<Is, E, V> {
    intervals: Is,
    pos: Option<LeftT<E>>,
    value: Option<Interval<E, V>>,
}

impl<Is, E, V> IntervalsCache<Is, E, V> {
    pub fn new(intervals: Is) -> IntervalsCache<Is, E, V> {
        IntervalsCache {
            intervals,
            pos: None,
            value: None,
        }
    }
}

impl<Is, E, V> Intervals for IntervalsCache<Is, E, V>
where
    Is: Intervals<Endpoint = E, Value = V>,
    E: Clone,
    V: Clone,
    LeftT<E>: PartialOrd<LeftT<E>>,
    LeftT<E>: PartialOrd<RightT<E>>,
{
    type Endpoint = E;
    type Value = V;

    fn peek_head(&mut self) -> Option<Interval<Self::Endpoint, Self::Value>> {
        self.head(self.pos.clone())
    }

    fn forward(&mut self, pos: LeftT<Self::Endpoint>) {
        self.pos = Some(pos)
    }

    fn head(
        &mut self,
        pos: Option<LeftT<Self::Endpoint>>,
    ) -> Option<Interval<Self::Endpoint, Self::Value>> {
        match pos {
            None => match self.pos {
                None => match self.value {
                    Some(_) => self.value.clone(),
                    None => {
                        self.value = self.intervals.head(None);
                        self.value.clone()
                    }
                },
                Some(_) => {
                    self.pos = None;
                    self.value = self.intervals.head(None);
                    self.value.clone()
                }
            },
            Some(ref p) => match self.pos {
                Some(ref ps) => {
                    if ps == p {
                        self.value.clone()
                    } else if (ps < p) {
                        match self.value {
                            Some(ref v) => {
                                if p <= &v.right() {
                                    self.value.clone()
                                } else {
                                    self.pos = pos.clone();
                                    self.value = self.intervals.head(pos);
                                    self.value.clone()
                                }
                            }
                            None => None,
                        }
                    } else {
                        self.pos = pos.clone();
                        self.value = self.intervals.head(pos);
                        self.value.clone()
                    }
                }
                None => {
                    self.pos = pos.clone();
                    self.value = self.intervals.head(pos);
                    self.value.clone()
                }
            },
        }
    }
}
