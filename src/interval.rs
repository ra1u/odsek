use core::cmp::Ord;
use core::cmp::Ordering;
use core::cmp::PartialOrd;
use core::option::*;

/// Endpoint can be either [Open](enum.Endpoint.html#variant.Open)
/// or [Closed](enum.Endpoint.html#variant.Closed)
#[derive(Debug, Clone, PartialEq)]
pub enum Endpoint<E> {
    /// Open endpoint does not contain point
    Open(E),
    /// Closed endpoint contains point
    Closed(E),
}

/// Interval is a range between two endpoints and a value
#[derive(Debug, Clone, PartialEq)]
pub struct Interval<T, V> {
    pub left_endpoint: LeftT<Endpoint<T>>,
    pub right_endpoint: RightT<Endpoint<T>>,
    pub value: V,
}

/// LeftT is left part of interval.
///
/// Underlying Endpoint value of an [interval](./struct.Interval.html)
/// is greater or equal compared to [LeftT](./enum.LEftT.html) endpoint value
#[derive(Debug, Clone, PartialEq)]
pub enum LeftT<T> {
    Left(T),
}

use LeftT::*;

/// RightT is right part of interval.
///
/// Underlying Endpoint value is greater or equal compared to [LeftT](./enum.RightT.html)
/// endpoint value
#[derive(Debug, Clone, PartialEq)]
pub enum RightT<T> {
    Right(T),
}
use RightT::*;

impl<T> RightT<T> {
    pub fn endpoint(&self) -> &T {
        let Right(v) = self;
        v
    }
}

impl<T> LeftT<T> {
    pub fn endpoint(&self) -> &T {
        let Left(v) = self;
        v
    }
}

impl<T> Endpoint<T>
where
    T: Clone,
{
    pub fn open(&self) -> Option<T> {
        match self {
            Endpoint::Open(v) => Some(v.clone()),
            Endpoint::Closed(_) => None,
        }
    }
    pub fn closed(&self) -> Option<T> {
        match self {
            Endpoint::Closed(v) => Some(v.clone()),
            Endpoint::Open(_) => None,
        }
    }
}

impl<T, V> Interval<T, V> {
    pub fn left(&self) -> LeftT<Endpoint<T>>
    where
        T: Clone,
    {
        self.left_endpoint.clone()
    }
    pub fn right(&self) -> RightT<Endpoint<T>>
    where
        T: Clone,
    {
        self.right_endpoint.clone()
    }
    pub fn value(&self) -> V
    where
        V: Copy,
    {
        self.value
    }
    pub fn ref_val(&self) -> Interval<T, &V>
    where
        T: Clone,
    {
        Interval::new_lr(
            self.left_endpoint.clone(),
            self.right_endpoint.clone(),
            &self.value,
        )
    }

    pub fn new(left_endpoint: Endpoint<T>, right_endpoint: Endpoint<T>, value: V) -> Self {
        Interval {
            left_endpoint: Left(left_endpoint),
            right_endpoint: Right(right_endpoint),
            value,
        }
    }
    pub fn new_lr(left: LeftT<Endpoint<T>>, right: RightT<Endpoint<T>>, value: V) -> Self {
        Interval {
            left_endpoint: left,
            right_endpoint: right,
            value,
        }
    }
}

impl<T> LeftT<Endpoint<T>> {
    pub fn into_right(self) -> RightT<Endpoint<T>> {
        let Left(x) = self;
        Right(x.toggle())
    }
}

impl<T> RightT<Endpoint<T>> {
    pub fn into_left(self) -> LeftT<Endpoint<T>> {
        let Right(x) = self;
        Left(x.toggle())
    }
}

// Left Left
impl<T> PartialOrd<LeftT<Endpoint<T>>> for LeftT<Endpoint<T>>
where
    T: Ord,
{
    fn partial_cmp(&self, other: &LeftT<Endpoint<T>>) -> Option<Ordering> {
        let Left(ref a) = self;
        let Left(ref b) = other;
        use Endpoint::*;
        use Ordering::*;
        match a {
            Open(x) => match b {
                Open(y) => Some(x.cmp(y)),
                Closed(y) => match x.cmp(y) {
                    Less => Some(Less),
                    Equal => Some(Greater),
                    Greater => Some(Greater),
                },
            },
            Closed(x) => match b {
                Open(y) => match x.cmp(y) {
                    Less => Some(Less),
                    Equal => Some(Less),
                    Greater => Some(Greater),
                },
                Closed(y) => Some(x.cmp(y)),
            },
        }
    }
}

// Right Right
impl<T> PartialOrd<RightT<Endpoint<T>>> for RightT<Endpoint<T>>
where
    T: Ord,
{
    fn partial_cmp(&self, other: &RightT<Endpoint<T>>) -> Option<Ordering> {
        let Right(ref a) = self;
        let Right(ref b) = other;
        use Endpoint::*;
        use Ordering::*;
        match a {
            Open(x) => match b {
                Open(y) => Some(x.cmp(y)),
                Closed(y) => match x.cmp(y) {
                    Less => Some(Less),
                    Equal => Some(Less),
                    Greater => Some(Greater),
                },
            },
            Closed(x) => match b {
                Open(y) => match x.cmp(y) {
                    Less => Some(Less),
                    Equal => Some(Greater),
                    Greater => Some(Greater),
                },
                Closed(y) => Some(x.cmp(y)),
            },
        }
    }
}

// Right Left
impl<T> PartialEq<LeftT<Endpoint<T>>> for RightT<Endpoint<T>>
where
    T: PartialEq,
{
    fn eq(&self, other: &LeftT<Endpoint<T>>) -> bool {
        let Right(ref a) = self;
        let Left(ref b) = other;
        match a == b {
            false => false,
            true => {
                // L == R only when both are close
                a.is_close() && b.is_close()
            }
        }
    }
}

impl<T> PartialOrd<LeftT<Endpoint<T>>> for RightT<Endpoint<T>>
where
    T: Ord,
{
    fn partial_cmp(&self, other: &LeftT<Endpoint<T>>) -> Option<Ordering> {
        let Right(ref a) = self;
        let Left(ref b) = other;
        use Endpoint::*;
        use Ordering::*;
        match a.unwrap_ref().cmp(b.unwrap_ref()) {
            Less => Some(Less),
            Greater => Some(Greater),
            Equal => match a {
                Open(_) => match b {
                    Open(_) => Some(Less),
                    Closed(_) => Some(Less),
                },
                Closed(_) => match b {
                    Open(_) => Some(Less),
                    Closed(_) => Some(Equal),
                },
            },
        }
    }
}

// Left Right
impl<T> PartialEq<RightT<Endpoint<T>>> for LeftT<Endpoint<T>>
where
    T: PartialEq,
{
    fn eq(&self, other: &RightT<Endpoint<T>>) -> bool {
        other.eq(self)
    }
}

impl<T> PartialOrd<RightT<Endpoint<T>>> for LeftT<Endpoint<T>>
where
    T: Ord,
{
    fn partial_cmp(&self, other: &RightT<Endpoint<T>>) -> Option<Ordering> {
        use Ordering::*;
        other.partial_cmp(self).map(|c| match c {
            Less => Greater,
            Equal => Equal,
            Greater => Less,
        })
    }
}

impl<E> Endpoint<E> {
    pub fn is_open(&self) -> bool {
        match self {
            Endpoint::Open(_) => true,
            Endpoint::Closed(_) => false,
        }
    }
    pub fn is_close(&self) -> bool {
        !self.is_open()
    }
    fn unwrap_ref(&self) -> &E {
        match self {
            Endpoint::Open(a) => a,
            Endpoint::Closed(a) => a,
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Endpoint::Open(a) => Endpoint::Closed(a),
            Endpoint::Closed(a) => Endpoint::Open(a),
        }
    }

    pub fn toggle_ref(&self) -> Self
    where
        E: Clone,
    {
        match self {
            Endpoint::Open(a) => Endpoint::Closed(a.clone()),
            Endpoint::Closed(a) => Endpoint::Open(a.clone()),
        }
    }
}
