use crate::interval::*;
use crate::intervals::*;
use crate::iterator::*;
use crate::IntervalsCache;
#[cfg(feature = "operators")]
use crate::IntervalsFromArray;
use crate::IntervalsMap;
use crate::IntervalsSingle;

#[cfg(feature = "operators")]
use core::ops::BitAnd;

/// Intervals returned when appliyng & opetaror on two Intervals
///
/// Lets say that 1st Intervals a is `Intervals<Position = T, Value = A>`
/// and 2nd Intervals b is `Intervals<Position = T, Value = B>`
/// Applying a & b reults in `Intervals<Position = T, Value = (A,B)>`
/// ```
/// use interval::*;
///
/// // create closed interval [a,b] conating value s
/// fn cc<T>(a: i32,b: i32,v: T) -> Interval<EndpointOC<i32>,T> {
///   Interval::new(EndpointOC::Closed(a), EndpointOC::Closed(b), v)
/// }
/// // create open interval (a,b) conating value s
/// fn oo<T>(a: i32,b: i32,v: T) -> Interval<EndpointOC<i32>,T> {
///   Interval::new(EndpointOC::Open(a), EndpointOC::Open(b), v)
/// }
/// // create half-open interval [a,b) conating value s
/// fn co<T>(a: i32,b: i32,v: T) -> Interval<EndpointOC<i32>,T> {
///   Interval::new(EndpointOC::Closed(a), EndpointOC::Open(b), v)
/// }
/// // create half-open interval (a,b] conating value s
/// fn oc<T>(a: i32,b: i32,v: T) -> Interval<EndpointOC<i32>,T> {
///   Interval::new(EndpointOC::Open(a), EndpointOC::Closed(b), v)
/// }
///
/// // create 2 vectors of intervals
/// let va = vec! [cc(1,3,"A1"),oc(5,6,"A2")];
/// let vb = vec![oo(2,6,"B1"),co(6,8,"B2")];
///
/// /*
/// // convert vectors into intervals
/// let ia = IntervalsFromIterator::new(va.into_iter());
/// let ib = IntervalsFromIterator::new(vb.into_iter());
///
/// // compose two intervals applying union operation
/// let ic = ia & ib;
/// // convert into vector of intervals
/// let vc = ic.into_iter().collect::<Vec<_>>();
///
/// assert_eq!(vc, vec!(
///   oc(2,3,("A1","B1")),
///   oo(5,6,("A2","B1")),
///   cc(6,6,("A2","B2")),
/// )); */
/// ```
pub struct IntervalsAnd<Ia, Ib> {
    i_a: Ia,
    i_b: Ib,
}

impl<Ia, Ib> IntervalsAnd<Ia, Ib> {
    pub fn new(i_a: Ia, i_b: Ib) -> Self {
        Self { i_a, i_b }
    }
}

impl<Ia, Ib, E> Intervals for IntervalsAnd<Ia, Ib>
where
    Ia: Intervals<Endpoint = E>,
    Ib: Intervals<Endpoint = E>,
    E: Clone,
    LeftT<E>: Ord,
    RightT<E>: Ord,
    LeftT<E>: PartialOrd<LeftT<E>>,
    LeftT<E>: PartialOrd<RightT<E>>,
    RightT<E>: PartialOrd<LeftT<E>>,
    RightT<E>: PartialOrd<RightT<E>>,
    Ia::Value: Copy,
    Ib::Value: Copy,
{
    type Endpoint = E;
    type Value = (Ia::Value, Ib::Value);
    fn peek_head(&mut self) -> Option<Interval<E, Self::Value>> {
        let mut ha = self.i_a.peek_head()?;
        let mut hb = self.i_b.peek_head()?;
        loop {
            let left = if ha.left() <= hb.left() {
                if ha.right() < hb.left() {
                    self.i_a.forward(hb.left());
                    ha = self.i_a.peek_head()?;
                    continue;
                }
                hb.left()
            } else {
                if hb.right() < ha.left() {
                    self.i_b.forward(ha.left());
                    hb = self.i_b.peek_head()?;
                    continue;
                }
                ha.left()
            };

            // right = min(ha.right(), hb.right())
            let right = if ha.right() <= hb.right() {
                ha.right()
            } else {
                hb.right()
            };
            return Some(Interval::new_lr(left, right, (ha.value(), hb.value())));
        }
    }
    fn forward(&mut self, pos: LeftT<E>) {
        self.i_a.forward(pos.clone());
        self.i_b.forward(pos);
    }

    fn head(&mut self, pos: Option<LeftT<Self::Endpoint>>) -> Option<Interval<E, Self::Value>> {
        let mut ha = self.i_a.head(pos.clone())?;
        let mut pos = match pos {
            None => ha.left(),
            Some(p) => ha.left().max(p),
        };
        let mut hb = self.i_b.head(Some(pos.clone()))?;
        pos = hb.left().max(pos.clone());
        loop {
            let mut ok = true;
            if pos > ha.right() {
                ok = false;
                pos = hb.left().max(pos);
                ha = self.i_a.head(Some(pos.clone()))?;
            }
            if pos > hb.right() {
                ok = false;
                pos = ha.left().max(pos);
                hb = self.i_b.head(Some(pos.clone()))?;
            }
            if ok {
                break;
            }
        }
        let e1 = ha.left().max(hb.left());
        let e2 = ha.right().min(ha.right());
        debug_assert!(pos.clone() <= e2.clone());
        Some(Interval::new_lr(e1, e2, (ha.value, hb.value)))
    }
}

/// Compose two [Intervals](./trait.Intervals.html) into IntervalsAnd .
/// both Intervals should have same [Position](./trait.Intervals.html#associatedtype.Position) type.
pub fn and<Ia, Ib>(a: Ia, b: Ib) -> IntervalsWrap<IntervalsAnd<Ia, Ib>> {
    let iand = IntervalsAnd::new(a, b);
    IntervalsWrap::new(iand)
}

pub fn and_cached<Ia, Ib>(a: Ia, b: Ib) -> IntervalsCache<IntervalsAnd<Ia, Ib>>
where
    IntervalsAnd<Ia, Ib>: Intervals,
{
    let io = IntervalsAnd::new(a, b);
    IntervalsCache::new(io)
}

#[cfg(feature = "operators")]
impl<I, Rhs> BitAnd<Rhs> for IntervalsWrap<I>
where
    IntervalsAnd<Self, Rhs>: Intervals,
    I: Intervals,
    Rhs: Intervals,
{
    type Output = IntervalsWrap<IntervalsAnd<Self, Rhs>>;
    fn bitand(self, c: Rhs) -> Self::Output {
        and(self, c)
    }
}

#[cfg(feature = "operators")]
impl<T, V, Ic> BitAnd<Ic> for IntervalsSingle<T, V>
where
    Self: Intervals,
    Ic: Intervals<Endpoint = <Self as Intervals>::Endpoint>,
{
    type Output = IntervalsWrap<IntervalsAnd<Self, Ic>>;
    fn bitand(self, c: Ic) -> Self::Output {
        and(self, c)
    }
}

#[cfg(feature = "operators")]
impl<'a, E, V, Rhs> BitAnd<Rhs> for IntervalsFromArray<'a, E, V>
where
    Self: Intervals,
    Rhs: Intervals<Endpoint = <Self as Intervals>::Endpoint>,
{
    type Output = IntervalsWrap<IntervalsAnd<Self, Rhs>>;
    fn bitand(self, c: Rhs) -> Self::Output {
        and(self, c)
    }
}

#[cfg(feature = "operators")]
impl<It, T, V, Ic> BitAnd<Ic> for IntervalsMap<It, T, V>
where
    Self: Intervals,
    Ic: Intervals<Endpoint = <Self as Intervals>::Endpoint>,
{
    type Output = IntervalsWrap<IntervalsAnd<Self, Ic>>;
    fn bitand(self, c: Ic) -> Self::Output {
        and(self, c)
    }
}
