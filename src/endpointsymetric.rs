use crate::interval::LeftT::*;
use crate::interval::RightT::*;
use crate::interval::*;
use core::cmp::Ordering;

/// Endpoint that contains only a value, without an Open/Close tag.
/// When used as a left endpoint it is Closed, when used as a right endpoint it is Open.
/// This is isomorphic to EndpointOC where left and right always have different open/close tags.
#[derive(Debug, Clone, PartialEq)]
pub struct EndpointSymetric<T>(pub T);

impl<T> EndpointToggle for EndpointSymetric<T> {
    fn toggle(self) -> Self {
        self
    }
}

impl<E> EndpointMap for EndpointSymetric<E> {
    type EndpointValue = E;
    fn map_endpoint(self, f: impl Fn(Self::EndpointValue) -> Self::EndpointValue) -> Self {
        EndpointSymetric(f(self.0))
    }
}

impl<T, U> EndpointMapInto<U> for EndpointSymetric<T> {
    type EndpointValue = T;
    type Output = EndpointSymetric<U>;
    fn map_endpoint_into(self, f: impl Fn(T) -> U) -> EndpointSymetric<U> {
        EndpointSymetric(f(self.0))
    }
}

impl<T> EndpointSymetric<T> {
    pub fn value(&self) -> &T {
        &self.0
    }

    pub fn into_value(self) -> T {
        self.0
    }
}

pub fn endpoint_sym<T>(value: T) -> EndpointSymetric<T> {
    EndpointSymetric(value)
}
// Left Left
impl<T> PartialOrd<LeftT<EndpointSymetric<T>>> for LeftT<EndpointSymetric<T>>
where
    T: Ord,
{
    fn partial_cmp(&self, other: &LeftT<EndpointSymetric<T>>) -> Option<Ordering> {
        let Left(ref a) = self;
        let Left(ref b) = other;
        Some(a.0.cmp(&b.0))
    }
}

// Right Right
impl<T> PartialOrd<RightT<EndpointSymetric<T>>> for RightT<EndpointSymetric<T>>
where
    T: Ord,
{
    fn partial_cmp(&self, other: &RightT<EndpointSymetric<T>>) -> Option<Ordering> {
        let Right(ref a) = self;
        let Right(ref b) = other;
        Some(a.0.cmp(&b.0))
    }
}

impl<T> Eq for LeftT<EndpointSymetric<T>> where T: Eq {}
impl<T> Eq for RightT<EndpointSymetric<T>> where T: Eq {}

impl<T> Ord for LeftT<EndpointSymetric<T>>
where
    T: Ord,
{
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

impl<T> Ord for RightT<EndpointSymetric<T>>
where
    T: Ord,
{
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use core::cmp::Ordering;

    use crate::EndpointSymetric;
    use crate::LeftT;
    use crate::RightT;

    #[test]
    fn toggle_is_identity() {
        use crate::EndpointToggle;
        let e = EndpointSymetric(5);
        let toggled = e.toggle();
        assert_eq!(toggled, EndpointSymetric(5));
    }

    #[test]
    fn map_endpoint() {
        use crate::EndpointMap;
        let e = EndpointSymetric(3);
        let mapped = e.map_endpoint(|x| x * 2);
        assert_eq!(mapped, EndpointSymetric(6));
    }

    #[test]
    fn left_left_cmp() {
        let a = LeftT::Left(EndpointSymetric(2));
        let b = LeftT::Left(EndpointSymetric(2));
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Equal));

        let a = LeftT::Left(EndpointSymetric(1));
        let b = LeftT::Left(EndpointSymetric(3));
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Less));
        assert_eq!(b.partial_cmp(&a), Some(Ordering::Greater));
    }

    #[test]
    fn right_right_cmp() {
        let a = RightT::Right(EndpointSymetric(2));
        let b = RightT::Right(EndpointSymetric(2));
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Equal));

        let a = RightT::Right(EndpointSymetric(1));
        let b = RightT::Right(EndpointSymetric(3));
        assert_eq!(a.partial_cmp(&b), Some(Ordering::Less));
        assert_eq!(b.partial_cmp(&a), Some(Ordering::Greater));
    }

    #[test]
    fn interval_with_symetric_endpoints() {
        use crate::Interval;
        // Represents [2, 5) — closed left, open right
        let iv = Interval::new(EndpointSymetric(2), EndpointSymetric(5), "A");
        assert_eq!(iv.left().endpoint().0, 2);
        assert_eq!(iv.right().endpoint().0, 5);
        assert_eq!(iv.value(), "A");
    }
}
