use core::cmp::Ordering;

#[cfg(feature = "operators")]
use crate::IntervalsMap;
#[cfg(feature = "operators")]
use crate::IntervalsSingle;
use crate::interval::*;
use crate::intervals::*;
use crate::iterator::*;

#[cfg(feature = "operators")]
use core::ops::BitOr;

//#[derive(Sized)]
pub struct IntervalsOr<Ia, Ib> {
    i_a: Ia,
    i_b: Ib,
}

impl<Ia, Ib> IntervalsOr<Ia, Ib> {
    pub fn new(i_a: Ia, i_b: Ib) -> Self {
        Self { i_a, i_b }
    }
}

impl<Ia, Ib, E> Intervals for IntervalsOr<Ia, Ib>
where
    Ia: Intervals<Endpoint = E>,
    Ib: Intervals<Endpoint = E>,
    E: Clone + EndpointToggle,
    LeftT<E>: PartialOrd<LeftT<E>>,
    LeftT<E>: PartialOrd<RightT<E>>,
    RightT<E>: PartialOrd<LeftT<E>>,
    RightT<E>: PartialOrd<RightT<E>>,
    Ia::Value: Copy,
    Ib::Value: Copy,
{
    type Endpoint = E;
    type Value = (Option<Ia::Value>, Option<Ib::Value>);
    fn peek_head(&mut self) -> Option<Interval<E, Self::Value>> {
        //self.i_a.peek_head()
        let ha = self.i_a.peek_head();
        let hb = self.i_b.peek_head();
        match ha {
            None => hb.map(|b| Interval::new_lr(b.left(), b.right(), (None, Some(b.value())))),
            Some(a) => match hb {
                None => Some(Interval::new_lr(
                    a.left(),
                    a.right(),
                    (Some(a.value()), None),
                )),
                Some(b) => {
                    let al = a.left();
                    let bl = b.left();
                    let ar = a.right();
                    let br = b.right();
                    use Ordering::*;
                    match al.partial_cmp(&bl).unwrap() {
                        Less => {
                            if ar <= bl {
                                Some(Interval::new_lr(al, ar, (Some(a.value()), None)))
                            } else {
                                Some(Interval::new_lr(
                                    al,
                                    bl.into_right(),
                                    (Some(a.value()), None),
                                ))
                            }
                        }
                        Equal => {
                            if ar <= br {
                                Some(Interval::new_lr(al, ar, (Some(a.value()), Some(b.value()))))
                            } else {
                                Some(Interval::new_lr(al, br, (Some(a.value()), Some(b.value()))))
                            }
                        }
                        Greater => {
                            if br <= al {
                                Some(Interval::new_lr(bl, br, (None, Some(b.value()))))
                            } else {
                                Some(Interval::new_lr(
                                    bl,
                                    al.into_right(),
                                    (None, Some(b.value())),
                                ))
                            }
                        }
                    }
                }
            },
        }
    }
    fn forward(&mut self, pos: LeftT<E>) {
        self.i_a.forward(pos.clone());
        self.i_b.forward(pos);
    }
}

pub fn or<Ia, Ib>(a: Ia, b: Ib) -> IntervalsOr<Ia, Ib> {
    IntervalsOr::new(a, b)
}

#[cfg(feature = "operators")]
impl<Ia, Ib, Ic> BitOr<Ic> for IntervalsOr<Ia, Ib> {
    type Output = IntervalsOr<Self, Ic>;
    fn bitor(self, c: Ic) -> Self::Output {
        or(self, c)
    }
}

#[cfg(feature = "operators")]
impl<T, V, Ic> BitOr<Ic> for IntervalsSingle<T, V> {
    type Output = IntervalsOr<Self, Ic>;
    fn bitor(self, c: Ic) -> Self::Output {
        or(self, c)
    }
}

#[cfg(feature = "operators")]
impl<It, T, F, Ic> BitOr<Ic> for IntervalsMap<It, T, F> {
    type Output = IntervalsOr<Self, Ic>;
    fn bitor(self, c: Ic) -> Self::Output {
        or(self, c)
    }
}

#[cfg(feature = "operators")]
impl<It, Ic> BitOr<Ic> for IntervalsIntoIter<It> {
    type Output = IntervalsOr<Self, Ic>;
    fn bitor(self, c: Ic) -> Self::Output {
        or(self, c)
    }
}
