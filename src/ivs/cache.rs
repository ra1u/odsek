use crate::interval::*;
use crate::intervals::*;

pub struct IntervalsCache<Is>
where
    Is: Intervals,
{
    intervals: Is,
    pos: Option<LeftT<Is::Endpoint>>,
    value: Option<Interval<Is::Endpoint, Is::Value>>,
}

impl<Is> IntervalsCache<Is>
where
    Is: Intervals,
{
    pub fn new(intervals: Is) -> IntervalsCache<Is> {
        IntervalsCache {
            intervals,
            pos: None,
            value: None,
        }
    }

    pub fn uncache(self) -> Is {
        self.intervals
    }
}

impl<Is> Intervals for IntervalsCache<Is>
where
    Is: Intervals,
    Is::Endpoint: Clone,
    Is::Value: Clone,
    LeftT<Is::Endpoint>: PartialOrd<LeftT<Is::Endpoint>>,
    LeftT<Is::Endpoint>: PartialOrd<RightT<Is::Endpoint>>,
{
    type Endpoint = Is::Endpoint;
    type Value = Is::Value;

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
                    } else if ps < p {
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
