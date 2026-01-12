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

impl<T> EndpointToggle for EndpointOC<T> {
    fn toggle(self) -> Self {
        match self {
            EndpointOC::Open(a) => EndpointOC::Closed(a),
            EndpointOC::Closed(a) => EndpointOC::Open(a),
        }
    }
}

impl<T> EndpointOC<T> {
    pub fn open(&self) -> Option<T>
    where
        T: Clone,
    {
        match self {
            EndpointOC::Open(a) => Some(a.clone()),
            EndpointOC::Closed(_) => None,
        }
    }
    pub fn closed(&self) -> Option<T>
    where
        T: Clone,
    {
        match self {
            EndpointOC::Open(_) => None,
            EndpointOC::Closed(a) => Some(a.clone()),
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

impl<T> Eq for LeftT<EndpointOC<T>> where T: Eq {}
impl<T> Eq for RightT<EndpointOC<T>> where T: Eq {}

impl<T> Ord for LeftT<EndpointOC<T>>
where
    T: Ord,
{
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

impl<T> Ord for RightT<EndpointOC<T>>
where
    T: Ord,
{
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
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

#[cfg(test)]
mod tests {
    use core::cmp::Ordering;

    use crate::EndpointOC;
    use crate::LeftT;
    use crate::RightT;

    // generic comparison macro used for test
    macro_rules! cmp_m {
        ($alr:ident, $aoc:ident, $blr:ident, $boc:ident,  $e:expr) => {
            // enpoints are equal
            let va = $alr(EndpointOC::$aoc(2));
            let vb = $blr(EndpointOC::$boc(2));

            let cc = va.partial_cmp(&vb);
            let cx = vb.partial_cmp(&va);

            assert_eq!(cc, Some($e));
            match ($e) {
                Ordering::Equal => assert_eq!(Some(Ordering::Equal), cx),
                Ordering::Less => assert_eq!(Some(Ordering::Greater), cx),
                Ordering::Greater => assert_eq!(Some(Ordering::Less), cx),
            }

            // va < vb
            let va = $alr(EndpointOC::$aoc(2));
            let vb = $blr(EndpointOC::$boc(3));

            assert_eq!(va.partial_cmp(&vb), Some(Ordering::Less));
            assert_eq!(vb.partial_cmp(&va), Some(Ordering::Greater));
        };
    }
    #[test]
    fn cmp_test() {
        let left = LeftT::<EndpointOC<i32>>::Left;
        let right = RightT::<EndpointOC<i32>>::Right;
        //Closed, Closed
        cmp_m!(left, Closed, left, Closed, Ordering::Equal);
        cmp_m!(left, Closed, right, Closed, Ordering::Equal);
        cmp_m!(right, Closed, right, Closed, Ordering::Equal);
        // Closed, Open
        cmp_m!(left, Closed, left, Open, Ordering::Less);
        cmp_m!(right, Open, left, Closed, Ordering::Less);
        cmp_m!(right, Closed, left, Open, Ordering::Less);
        cmp_m!(right, Open, right, Closed, Ordering::Less);
        // Open, Open
        cmp_m!(left, Open, left, Open, Ordering::Equal);
        cmp_m!(right, Open, left, Open, Ordering::Less);
        cmp_m!(right, Open, right, Open, Ordering::Equal);
    }
}
