use crate::interval::LeftT::*;
use crate::interval::RightT::*;
use crate::interval::*;
use core::cmp::Ordering;

/// Endpoint can be either [Open](enum.Endpoint.html#variant.Open)
/// or [Closed](enum.Endpoint.html#variant.Closed)
#[derive(Debug, Clone, PartialEq)]
pub enum EndpointOC<T> {
    /// Open endpoint does not contain point
    Open(T),
    /// Closed endpoint contains point
    Closed(T),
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

impl<T> EndpointPosition for EndpointOC<T> {
    type Position = T;
}

impl<T> EndpointToggle for EndpointOC<T> {
    fn toggle(self) -> Self {
        match self {
            EndpointOC::Open(a) => EndpointOC::Closed(a),
            EndpointOC::Closed(a) => EndpointOC::Open(a),
        }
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
