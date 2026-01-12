use core::cmp::Ordering;

#[cfg(feature = "operators")]
use crate::IntervalsFromArray;
use crate::interval::*;
use crate::intervals::*;
use crate::iterator::*;
use crate::IntervalsCache;
use crate::IntervalsSingle;

use crate::IntervalsMap;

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
    fn head(&mut self, pos: Option<LeftT<Self::Endpoint>>) -> Option<Interval<E, Self::Value>> {
        let i_a = self.i_a.head(pos.clone());
        let i_b = self.i_b.head(pos.clone());
        // one is none
        if i_a.is_none() {
            return i_b.map(|v| Interval {
                left_endpoint: v.left(),
                right_endpoint: v.right(),
                value: (None, Some(v.value())),
            });
        }
        if i_b.is_none() {
            return i_a.map(|v| Interval {
                left_endpoint: v.left(),
                right_endpoint: v.right(),
                value: (Some(v.value()), None),
            });
        }

        let a = i_a.unwrap();
        let a1 = match pos.clone() {
            Some(p) => {
                if a.left() < p.clone() {
                    p.clone()
                } else {
                    a.left()
                }
            }
            None => a.left(),
        };

        let b = i_b.unwrap();
        let b1 = match pos {
            Some(p) => {
                if b.left() < p.clone() {
                    p.clone()
                } else {
                    b.left()
                }
            }
            None => b.left(),
        };

        use Ordering::*;

        let r = match a1.partial_cmp(&b1).unwrap() {
            Less => {
                let b2 = b1.into_right();
                let right: RightT<E> = if a.right() < b2 { a.right() } else { b2 };
                debug_assert!(a1 <= right);
                Interval::new_lr(a1, right, (Some(a.value()), None))
            }
            Greater => {
                let a2 = a1.into_right();
                let right: RightT<E> = if b.right() < a2 { b.right() } else { a2 };
                debug_assert!(b1 <= right);
                Interval::new_lr(b1, right, (None, Some(b.value())))
            }
            Equal => {
                let c = if a.right() < b.right() {
                    a.right()
                } else {
                    b.right()
                };
                Interval::new_lr(a.left(), c, (Some(a.value()), Some(b.value())))
            }
        };
        Some(r)
    }
}

pub fn or<Ia, Ib>(a: Ia, b: Ib) -> IntervalsWrap<IntervalsOr<Ia, Ib>> {
    let ior = IntervalsOr::new(a, b);
    IntervalsWrap::new(ior)
}

pub fn or_cached<Ia, Ib>(a: Ia, b: Ib) -> IntervalsCache<IntervalsOr<Ia, Ib>>
where
    IntervalsOr<Ia, Ib>: Intervals,
{
    let io = IntervalsOr::new(a, b);
    IntervalsCache::new(io)
}

#[cfg(feature = "operators")]
impl<I, Rhs> BitOr<Rhs> for IntervalsWrap<I>
where
    IntervalsOr<Self, Rhs>: Intervals,
{
    type Output = IntervalsWrap<IntervalsOr<Self, Rhs>>;
    fn bitor(self, c: Rhs) -> Self::Output {
        or(self, c)
    }
}

#[cfg(feature = "operators")]
impl<T, V, Ic> BitOr<Ic> for IntervalsSingle<T, V> {
    type Output = IntervalsWrap<IntervalsOr<Self, Ic>>;
    fn bitor(self, c: Ic) -> Self::Output {
        or(self, c)
    }
}

#[cfg(feature = "operators")]
impl<'a, E, V, Rhs> BitOr<Rhs> for IntervalsFromArray<'a, E, V>
where
    Self: Intervals,
    Rhs: Intervals<Endpoint = <Self as Intervals>::Endpoint>,
{
    type Output = IntervalsWrap<IntervalsOr<Self, Rhs>>;
    fn bitor(self, c: Rhs) -> Self::Output {
        or(self, c)
    }
}


#[cfg(feature = "operators")]
impl<It, T, F, Ic> BitOr<Ic> for IntervalsMap<It, T, F> {
    type Output = IntervalsWrap<IntervalsOr<Self, Ic>>;
    fn bitor(self, c: Ic) -> Self::Output {
        or(self, c)
    }
}

#[cfg(feature = "operators")]
impl<It, Rhs> BitOr<Rhs> for IntervalsCache<It>
where
    It: Intervals,
    IntervalsOr<Self, Rhs>: Intervals,
{
    type Output = IntervalsCache<IntervalsOr<Self, Rhs>>;
    fn bitor(self, c: Rhs) -> Self::Output {
        or_cached(self, c)
    }
}
