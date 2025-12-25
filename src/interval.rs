use core::cmp::Ord;
use core::cmp::Ordering;
use core::cmp::PartialOrd;
use core::option::*;

/// Endpoint can be either [Open](enum.Endpoint.html#variant.Open)
/// or [Closed](enum.Endpoint.html#variant.Closed)
#[derive(Debug, Clone, PartialEq)]
pub enum EndpointOC<T> {
    /// Open endpoint does not contain point
    Open(T),
    /// Closed endpoint contains point
    Closed(T),
}

pub trait EndpointPosition {
    type Position;
}

impl<T> EndpointPosition for EndpointOC<T> {
    type Position = T;
}

pub trait EndpointToggle {
    fn toggle(self) -> Self;
}


impl<T> EndpointToggle for EndpointOC<T> {
    fn toggle(self) -> Self {
        match self {
            EndpointOC::Open(a) => EndpointOC::Closed(a),
            EndpointOC::Closed(a) => EndpointOC::Open(a),
        }
    }
}

/// Interval is a range between two endpoints and a value
#[derive(Debug, Clone, PartialEq)]
pub struct Interval<E, V> {
    pub left_endpoint: LeftT<E>,
    pub right_endpoint: RightT<E>,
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

impl<T> EndpointOC<T>
where
    T: Clone,
{
    pub fn open(&self) -> Option<T> {
        match self {
            EndpointOC::Open(v) => Some(v.clone()),
            EndpointOC::Closed(_) => None,
        }
    }
    pub fn closed(&self) -> Option<T> {
        match self {
            EndpointOC::Closed(v) => Some(v.clone()),
            EndpointOC::Open(_) => None,
        }
    }
}

impl<E, V> Interval<E, V> {
    pub fn left(&self) -> LeftT<E>
    where
        E: Clone,
    {
        self.left_endpoint.clone()
    }
    pub fn right(&self) -> RightT<E>
    where
        E: Clone,
    {
        self.right_endpoint.clone()
    }
    pub fn value(&self) -> V
    where
        V: Copy,
    {
        self.value
    }
    pub fn ref_val(&self) -> Interval<E, &V>
    where
        E: Clone,
    {
        Interval::new_lr(
            self.left_endpoint.clone(),
            self.right_endpoint.clone(),
            &self.value,
        )
    }

    pub fn new(left_endpoint: E, right_endpoint: E, value: V) -> Self {
        Interval {
            left_endpoint: Left(left_endpoint),
            right_endpoint: Right(right_endpoint),
            value,
        }
    }
    pub fn new_lr(left: LeftT<E>, right: RightT<E>, value: V) -> Self {
        Interval {
            left_endpoint: left,
            right_endpoint: right,
            value,
        }
    }
}

impl<E> LeftT<E> where E : EndpointToggle {
    pub fn into_right(self) -> RightT<E> {
        let Left(x) = self;
        Right(x.toggle())
    }
}

impl<E> RightT<E> where E : EndpointToggle {
    pub fn into_left(self) -> LeftT<E> {
        let Right(x) = self;
        Left(x.toggle())
    }
}


// Left Left
impl<T> PartialOrd<LeftT<EndpointOC<T>>> for LeftT<EndpointOC<T>>
where
    T: Ord,
{
    fn partial_cmp(&self, other: &LeftT<EndpointOC<T>>) -> Option<Ordering> {
        let Left(ref a) = self;
        let Left(ref b) = other;
        use EndpointOC::*;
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
impl<T> PartialOrd<RightT<EndpointOC<T>>> for RightT<EndpointOC<T>>
where
    T: Ord,
{
    fn partial_cmp(&self, other: &RightT<EndpointOC<T>>) -> Option<Ordering> {
        let Right(ref a) = self;
        let Right(ref b) = other;
        use EndpointOC::*;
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
impl<T> PartialEq<LeftT<EndpointOC<T>>> for RightT<EndpointOC<T>>
where
    T: PartialEq,
{
    fn eq(&self, other: &LeftT<EndpointOC<T>>) -> bool {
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

impl<T> PartialOrd<LeftT<EndpointOC<T>>> for RightT<EndpointOC<T>>
where
    T: Ord,
{
    fn partial_cmp(&self, other: &LeftT<EndpointOC<T>>) -> Option<Ordering> {
        let Right(ref a) = self;
        let Left(ref b) = other;
        use EndpointOC::*;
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
impl<T> PartialEq<RightT<EndpointOC<T>>> for LeftT<EndpointOC<T>>
where
    T: PartialEq,
{
    fn eq(&self, other: &RightT<EndpointOC<T>>) -> bool {
        other.eq(self)
    }
}

impl<T> PartialOrd<RightT<EndpointOC<T>>> for LeftT<EndpointOC<T>>
where
    T: Ord,
{
    fn partial_cmp(&self, other: &RightT<EndpointOC<T>>) -> Option<Ordering> {
        use Ordering::*;
        other.partial_cmp(self).map(|c| match c {
            Less => Greater,
            Equal => Equal,
            Greater => Less,
        })
    }
}

impl<E> EndpointOC<E> {
    pub fn is_open(&self) -> bool {
        match self {
            EndpointOC::Open(_) => true,
            EndpointOC::Closed(_) => false,
        }
    }
    pub fn is_close(&self) -> bool {
        !self.is_open()
    }
    fn unwrap_ref(&self) -> &E {
        match self {
            EndpointOC::Open(a) => a,
            EndpointOC::Closed(a) => a,
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            EndpointOC::Open(a) => EndpointOC::Closed(a),
            EndpointOC::Closed(a) => EndpointOC::Open(a),
        }
    }

    pub fn toggle_ref(&self) -> Self
    where
        E: Clone,
    {
        match self {
            EndpointOC::Open(a) => EndpointOC::Closed(a.clone()),
            EndpointOC::Closed(a) => EndpointOC::Open(a.clone()),
        }
    }
}
