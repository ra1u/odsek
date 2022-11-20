use core::clone::Clone;
use core::cmp::Ordering;
use core::cmp::PartialOrd;
use core::iter::Iterator;
use core::option::Option;

#[derive(Debug, Clone, PartialEq)]
pub enum Endpoint<E> {
    Open(E),
    Closed(E),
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
    fn unwrap_ref(&'_ self) -> &'_ E {
        match self {
            Endpoint::Open(a) => a,
            Endpoint::Closed(a) => a,
        }
    }

    pub fn invert(self) -> Self {
        match self {
            Endpoint::Open(a) => Endpoint::Closed(a),
            Endpoint::Closed(a) => Endpoint::Open(a),
        }
    }

    pub fn not(&self) -> Self
    where
        E: Clone,
    {
        match self {
            Endpoint::Open(a) => Endpoint::Closed(a.clone()),
            Endpoint::Closed(a) => Endpoint::Open(a.clone()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Interval<T, V> {
    left: Endpoint<T>,
    right: Endpoint<T>,
    value: V,
}

impl<T, V> Interval<T, V> {
    pub fn contains(&self, point: &T) -> Ordering
    where
        T: PartialOrd,
    {
        let left: &T = self.left.unwrap_ref();
        let cl = point.partial_cmp(left).unwrap();
        match cl {
            Ordering::Less => Ordering::Less,
            Ordering::Equal => match self.left {
                Endpoint::Open(_) => Ordering::Less,
                Endpoint::Closed(_) => Ordering::Equal,
            },
            Ordering::Greater => {
                let right = self.right.unwrap_ref();
                let cr = point.partial_cmp(right).unwrap();
                match cr {
                    Ordering::Less => Ordering::Equal,
                    Ordering::Equal => match self.right {
                        Endpoint::Closed(_) => Ordering::Equal,
                        Endpoint::Open(_) => Ordering::Greater,
                    },
                    Ordering::Greater => Ordering::Greater,
                }
            }
        }
    }

    pub fn new_open_open(left: T, right: T, value: V) -> Self
    where
        T: PartialOrd,
    {
        assert!(left < right);
        Interval {
            left: Endpoint::Open(left),
            right: Endpoint::Open(right),
            value,
        }
    }

    pub fn new_open_closed(left: T, right: T, value: V) -> Self
    where
        T: PartialOrd,
    {
        assert!(left < right);
        Interval {
            left: Endpoint::Open(left),
            right: Endpoint::Closed(right),
            value,
        }
    }

    pub fn new_closed_open(left: T, right: T, value: V) -> Self
    where
        T: PartialOrd,
    {
        assert!(left < right);
        Interval {
            left: Endpoint::Closed(left),
            right: Endpoint::Open(right),
            value,
        }
    }

    pub fn new_closed_closed(left: T, right: T, value: V) -> Self
    where
        T: PartialOrd,
    {
        assert!(left <= right);
        Interval {
            left: Endpoint::Closed(left),
            right: Endpoint::Closed(right),
            value,
        }
    }

    pub fn new(left: Endpoint<T>, right: Endpoint<T>, value: V) -> Self {
        Interval { left, right, value }
    }

    pub fn iter(self) -> IntervalSingle<T, V> {
        IntervalSingle {
            interval: Some(self),
        }
    }
}

/*
fn into_val_ref<T, V>(oit: &'_ Option<Interval<T, V>>) -> Option<&'_ V> {
    match oit {
        None => None,
        Some(ref it) => Some(&it.value),
    }
}
 */

#[test]
fn test_contains_cc() {
    let icc = Interval::new_closed_closed(1, 3, ());
    assert_eq!(icc.contains(&0), Ordering::Less);
    assert_eq!(icc.contains(&1), Ordering::Equal);
    assert_eq!(icc.contains(&2), Ordering::Equal);
    assert_eq!(icc.contains(&3), Ordering::Equal);
    assert_eq!(icc.contains(&4), Ordering::Greater);
}
#[test]
fn test_contains_co() {
    let ico = Interval::new_closed_open(1, 3, ());
    assert_eq!(ico.contains(&0), Ordering::Less);
    assert_eq!(ico.contains(&1), Ordering::Equal);
    assert_eq!(ico.contains(&2), Ordering::Equal);
    assert_eq!(ico.contains(&3), Ordering::Greater);
    assert_eq!(ico.contains(&4), Ordering::Greater);
}

#[test]
fn test_contains_oc() {
    let ioc = Interval::new_open_closed(1, 3, ());
    assert_eq!(ioc.contains(&0), Ordering::Less);
    assert_eq!(ioc.contains(&1), Ordering::Less);
    assert_eq!(ioc.contains(&2), Ordering::Equal);
    assert_eq!(ioc.contains(&3), Ordering::Equal);
    assert_eq!(ioc.contains(&4), Ordering::Greater);
}

#[test]
fn test_contains_oo() {
    let ioo = Interval::new_open_open(1, 3, ());
    assert_eq!(ioo.contains(&0), Ordering::Less);
    assert_eq!(ioo.contains(&1), Ordering::Less);
    assert_eq!(ioo.contains(&2), Ordering::Equal);
    assert_eq!(ioo.contains(&3), Ordering::Greater);
    assert_eq!(ioo.contains(&4), Ordering::Greater);
}

pub trait IntervalSet {
    type Position;
    type Value;
    fn next_interval(&mut self) -> Option<Interval<Self::Position, Self::Value>>;
    //fn start_at(&mut self, p: &Self::Position);
}

pub struct IntervalSetIter<I> {
    iter: I,
}

pub trait IntervalSetIterT {
    type Iter;
    fn into_interval(self) -> IntervalSetIter<Self::Iter>;
}

impl<I: Iterator> IntervalSetIterT for I {
    type Iter = Self;
    fn into_interval(self) -> IntervalSetIter<Self> {
        IntervalSetIter { iter: self }
    }
}

impl<I: Iterator> Iterator for IntervalSetIter<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}

impl<T, V, I> IntervalSet for IntervalSetIter<I>
where
    I: Iterator<Item = Interval<T, V>>,
{
    type Position = T;
    type Value = V;
    fn next_interval(&mut self) -> Option<Interval<Self::Position, Self::Value>> {
        self.iter.next()
    }
}

/*
impl<T,V, I : Iterator<Item = Interval<T, V>> > IntervalSet for I
{
    type Position = T;
    type Value = V;
    fn next_interval(&mut self) -> Option<Interval<T, V>> {
        self.next()
    }
}
*/

/*
impl<T,V, I : Iterator<Item = Interval<T, V>> > IntervalSet for I
{
    type Position = T;
    type Value = V;
    fn next_interval(&mut self) -> Option<Interval<T, V>> {
        self.next()
    }
}
*/

/*
impl<T,V, I > Iterator for I
    where I : IntervalSet<Position = T,  Value = V >
{
    type Item = Interval<T, V>;
    fn next(&mut self) -> Option<Interval<T, V>> {
        self.next_interval()
    }
}
*/

pub struct IntervalSingle<T, V> {
    interval: Option<Interval<T, V>>,
}

impl<T, V> IntervalSet for IntervalSingle<T, V> {
    type Position = T;
    type Value = V;
    fn next_interval(&mut self) -> Option<Interval<T, V>> {
        self.interval.take()
    }
}

impl<T, V> Iterator for IntervalSingle<T, V> {
    type Item = Interval<T, V>;
    fn next(&mut self) -> Option<Self::Item> {
        self.next_interval()
    }
}

/*
impl<T, V> IntervalSet for IntervalSingle<T, V> {
    type Position = T;
    type Value = V;
    fn next_interval(&mut self) -> Option<Interval<Self::Position, Self::Value>> {
        self.interval.take()
    }
}
*/

/*
impl<T: PartialOrd + Copy, V> IntervalSet for IntervalSingle<T, V> {
    type Position = T;
    type Value = V;
    fn next_interval(&mut self) -> Option<Interval<T, V>> {
        self.interval.take()
    }
}
*/

/*
impl<T,V,I>  Iterator for IntervalSetIter<T,V,I> where I : Iterator<Item = Interval<T, V>> {
    type Item = Interval<T, V>;
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}
*/

struct IntervalCache<I: IntervalSet> {
    inter: Option<I>,
    cache: Option<Interval<I::Position, I::Value>>,
}

impl<I: IntervalSet> IntervalCache<I> {
    pub fn new(i: I) -> IntervalCache<I> {
        IntervalCache {
            inter: Some(i),
            cache: None,
        }
    }

    fn perpare_cache(&mut self) {
        if self.cache.is_none() {
            if let Some(ref mut it) = self.inter {
                self.cache = it.next_interval();
                if self.cache.is_none() {
                    // iterator is exausetd
                    self.inter = None;
                }
            }
        }
    }

    // return true where are no available intervals
    // valid only after perpare_cache is called
    fn exausted(&self) -> bool {
        self.inter.is_none()
    }

    fn pop_head<V>(&mut self, it: &Interval<I::Position, V>)
    where
        I::Position: PartialOrd + Clone,
    {
        //debug_assert!(self.cache.is_some());
        let c = self.cache.as_mut().unwrap();
        debug_assert!(it.left == c.left);
        let it_r_ref = it.right.unwrap_ref();
        let c_r_ref = c.right.unwrap_ref();
        use Ordering::*;
        match it_r_ref.partial_cmp(c_r_ref).unwrap() {
            Less => {
                c.left = it.right.not();
            }
            Equal => {
                if c.right == it.right {
                    self.cache = None;
                } else if it.right.is_open() {
                    c.left = c.right.clone();
                    debug_assert!(c.left.is_close());
                } else {
                    panic!(
                        "can not pop when it.right.is_closed() and self.cache.right.is_closed()"
                    );
                }
            }
            Greater => panic!("can not pop when it > internal generator"),
        }
    }
}

pub struct IntervalSetOr<Ia: IntervalSet, Ib: IntervalSet, F> {
    i_a: IntervalCache<Ia>,
    i_b: IntervalCache<Ib>,

    fun_or: F,
}

impl<Ia: IntervalSet, Ib: IntervalSet, F> IntervalSetOr<Ia, Ib, F> {
    pub fn new(ia: Ia, ib: Ib, f: F) -> IntervalSetOr<Ia, Ib, F> {
        IntervalSetOr {
            i_a: IntervalCache::new(ia),
            i_b: IntervalCache::new(ib),
            fun_or: f,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub(crate) enum Either3<T> {
    Left(T),
    Right(T),
    Both(T),
}

pub(crate) fn head_of<T, Va, Vb>(
    a: &Interval<T, Va>,
    b: &Interval<T, Vb>,
) -> Either3<Interval<T, ()>>
where
    T: PartialOrd + Clone,
{
    let la = a.left.unwrap_ref();
    let lb = b.left.unwrap_ref();

    let ra = a.right.unwrap_ref();
    let rb = b.right.unwrap_ref();

    use Either3::*;
    use Ordering::*;
    match la.partial_cmp(lb).unwrap() {
        Less => match ra.partial_cmp(lb).unwrap() {
            Less => Left(Interval::new(a.left.clone(), a.right.clone(), ())),
            Greater => Left(Interval::new(a.left.clone(), b.left.not(), ())),
            Equal => {
                if a.right.is_open() {
                    Left(Interval::new(a.left.clone(), a.right.clone(), ()))
                } else {
                    Left(Interval::new(a.left.clone(), b.left.not(), ()))
                }
            }
        },
        Greater => match rb.partial_cmp(la).unwrap() {
            Less => Right(Interval::new(b.left.clone(), b.right.clone(), ())),
            Greater => Right(Interval::new(b.left.clone(), a.left.not(), ())),
            Equal => {
                if b.right.is_open() {
                    Right(Interval::new(b.left.clone(), b.right.clone(), ()))
                } else {
                    Right(Interval::new(b.left.clone(), a.left.not(), ()))
                }
            }
        },
        Equal => {
            if a.left == b.left {
                match ra.partial_cmp(rb).unwrap() {
                    Less => Both(Interval::new(a.left.clone(), a.right.clone(), ())),
                    Greater => Both(Interval::new(b.left.clone(), b.right.clone(), ())),
                    Equal => {
                        if a.right.is_open() {
                            Both(Interval::new(a.left.clone(), a.right.clone(), ()))
                        } else {
                            Both(Interval::new(b.left.clone(), b.right.clone(), ()))
                        }
                    }
                }
            } else {
                #[allow(clippy::collapsible_else_if)]
                if a.left.is_close() {
                    Left(Interval::new_closed_closed(la.clone(), la.clone(), ()))
                } else {
                    Right(Interval::new_closed_closed(la.clone(), la.clone(), ()))
                }
            }
        }
    }
}

#[test]
fn test_head() {
    let oo12 = Interval::new_open_open(1, 2, ());
    let oo13 = Interval::new_open_open(1, 3, ());
    let oo24 = Interval::new_open_open(2, 4, ());

    let oc12 = Interval::new_open_closed(1, 2, ());
    let oc13 = Interval::new_open_closed(1, 3, ());

    let co12 = Interval::new_closed_open(1, 2, ());
    let co13 = Interval::new_closed_open(1, 3, ());
    let co24 = Interval::new_closed_open(2, 4, ());
    let co34 = Interval::new_closed_open(3, 4, ());

    let cc11 = Interval::new_closed_closed(1, 1, ());
    let cc12 = Interval::new_closed_closed(1, 2, ());
    let cc13 = Interval::new_closed_closed(1, 3, ());

    fn both<T: Clone>(v: &T) -> Either3<T> {
        Either3::Both(v.clone())
    }
    fn left<T: Clone>(v: &T) -> Either3<T> {
        Either3::Left(v.clone())
    }
    fn right<T: Clone>(v: &T) -> Either3<T> {
        Either3::Right(v.clone())
    }

    assert_eq!(head_of(&oo13, &oo13), both(&oo13));
    assert_eq!(head_of(&oc13, &oc13), both(&oc13));
    assert_eq!(head_of(&co13, &co13), both(&co13));
    assert_eq!(head_of(&cc13, &cc13), both(&cc13));

    assert_eq!(head_of(&cc13, &oo13), left(&cc11));
    assert_eq!(head_of(&oo13, &co13), right(&cc11));

    assert_eq!(head_of(&cc13, &oo24), left(&cc12));
    assert_eq!(head_of(&oo24, &cc13), right(&cc12));

    assert_eq!(head_of(&cc13, &co24), left(&co12));
    assert_eq!(head_of(&co24, &cc13), right(&co12));

    assert_eq!(head_of(&oc13, &co24), left(&oo12));
    assert_eq!(head_of(&co24, &oc13), right(&oo12));

    assert_eq!(head_of(&oo13, &oo24), left(&oc12));
    assert_eq!(head_of(&oo24, &oo13), right(&oc12));

    assert_eq!(head_of(&cc12, &co34), left(&cc12));
    assert_eq!(head_of(&co12, &co34), left(&co12));
    assert_eq!(head_of(&oc12, &co34), left(&oc12));
    assert_eq!(head_of(&oo12, &co34), left(&oo12));

    assert_eq!(head_of(&co34, &cc12), right(&cc12));
    assert_eq!(head_of(&co34, &co12), right(&co12));
    assert_eq!(head_of(&co34, &oc12), right(&oc12));
    assert_eq!(head_of(&co34, &oo12), right(&oo12));
}

impl<T, V, Ia, Ib, F> IntervalSet for IntervalSetOr<Ia, Ib, F>
where
    //Self: IntervalSet,
    T: PartialOrd + Copy + Clone,
    F: Fn(Option<&Ia::Value>, Option<&Ib::Value>) -> Option<V>,
    Ia: IntervalSet<Position = T>,
    Ib: IntervalSet<Position = T>,
{
    //type Item = Interval<T, V>;
    type Position = T;
    type Value = V;
    fn next_interval(&mut self) -> Option<Interval<T, V>> {
        //self.next_interval()
        self.i_a.perpare_cache();
        self.i_b.perpare_cache();
        if self.i_a.exausted() && self.i_b.exausted() {
            return None;
        }

        use Either3::*;
        if let Some(ref mut a) = self.i_a.cache {
            if let Some(ref mut b) = self.i_b.cache {
                let m = head_of(a, b);
                match m {
                    Left(ref i) => {
                        debug_assert!(a.left == i.left);
                        let r = (self.fun_or)(Some(&a.value), None);
                        self.i_a.pop_head(i);
                        Some(Interval::new(i.left.clone(), i.right.clone(), r?))
                    }
                    Right(ref i) => {
                        debug_assert!(b.left == i.left);
                        let r = (self.fun_or)(None, Some(&b.value));
                        self.i_b.pop_head(i);
                        Some(Interval::new(i.left.clone(), i.right.clone(), r?))
                    }
                    Both(ref i) => {
                        debug_assert!(a.left == i.left);
                        debug_assert!(b.left == i.left);
                        let r = (self.fun_or)(Some(&a.value), Some(&b.value));
                        self.i_a.pop_head(i);
                        self.i_b.pop_head(i);
                        Some(Interval::new(i.left.clone(), i.right.clone(), r?))
                    }
                }
            } else {
                // just a
                let z = (self.fun_or)(Some(&a.value), None);
                let r = Some(Interval::new(a.left.clone(), a.right.clone(), z?));
                self.i_a.cache = None;
                r
            }
        } else {
            // just b
            let b = self.i_b.cache.as_ref().unwrap();
            let z = (self.fun_or)(None, Some(&b.value));
            let r = Some(Interval::new(b.left.clone(), b.right.clone(), z?));
            self.i_b.cache = None;
            r
        }
    }
}

impl<T, V, Ia, Ib, F> Iterator for IntervalSetOr<Ia, Ib, F>
where
    T: PartialOrd + Copy + Clone,
    F: Fn(Option<&Ia::Value>, Option<&Ib::Value>) -> Option<V>,
    Ia: IntervalSet<Position = T>,
    Ib: IntervalSet<Position = T>,
{
    type Item = Interval<T, V>;
    fn next(&mut self) -> Option<Self::Item> {
        self.next_interval()
    }
}

/*
#[allow(dead_code)]
fn test_compile() {
    let ita = IntervalSingle {
        interval: Some(Interval::new_open_closed(1, 3, ())),
    };

    let itb = IntervalSingle {
        interval: Some(Interval::new_open_closed(2, 4, ())),
    };

    fn fun(a: Option<&()>, b: Option<&()>) -> Option<u32> {
        let mut r = 0;
        if a.is_some() {
            r += 1;
        }
        if b.is_some() {
            r += 1;
        }
        if r > 0 {
            Some(r)
        } else {
            None
        }
    }

    let mut itor = IntervalSetOr::new(ita, itb, fun);

    itor.next_interval();
}
*/
