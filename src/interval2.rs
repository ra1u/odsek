use core::clone::Clone;
use core::cmp::Ordering;
use core::cmp::PartialOrd;
use core::iter::Iterator;
use core::marker::PhantomData;
use core::option::Option;

/*
trait GetRef {
    type Ref;
    fn get_ref<'a>(&'a self) -> &'a Self::Ref;
}
*/

#[derive(Debug, Clone, PartialEq)]
pub enum Endpoint<E> {
    Open(E),
    Closed(E),
}

/*
impl<E> GetRef for Endpoint<E> {
    type Ref  = E;
    fn get_ref<'x>(&'x self) -> &'x E{
        match& self {
            Endpoint::Open(x) => x,
            Endpoint::Closed(x) => x,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LR<E> {
    Left(E),
    Right(E)
}

impl<E> GetRef for LR<E> {
    type Ref  = E;
    fn get_ref<'x>(&'x self) -> &'x E{
        match& self {
            LR::Left(x) => x,
            LR::Right(x) => x,
        }
    }
}


impl<E> LR<Endpoint<E>> {
    pub fn get_ref_lre<'x>(&'x self) -> &'x E{
        self.get_ref().get_ref()
    }
}
*/

#[derive(Debug, Clone, PartialEq)]
pub struct IntervalX<T, V> {
    left_endpoint: Endpoint<T>,
    right_endpoint: Endpoint<T>,
    value: V,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LeftT<T> {
    Left(T),
}

use LeftT::*;

#[derive(Debug, Clone, PartialEq)]
pub enum RightT<T> {
    Right(T),
}
use RightT::*;

impl<T, V> IntervalX<T, V>
where
    T: Clone,
{
    pub fn left(&self) -> LeftT<Endpoint<T>> {
        Left(self.left_endpoint.clone())
    }
    pub fn right(&self) -> RightT<Endpoint<T>> {
        Right(self.left_endpoint.clone())
    }
}

impl<T, V> IntervalX<T, V> {
    pub fn new(left_endpoint: Endpoint<T>, right_endpoint: Endpoint<T>, value: V) -> Self {
        IntervalX {
            left_endpoint,
            right_endpoint,
            value,
        }
    }
    pub fn new_lr(left: LeftT<Endpoint<T>>, right: RightT<Endpoint<T>>, value: V) -> Self {
        let Left(left_endpoint) = left;
        let Right(right_endpoint) = right;
        IntervalX {
            left_endpoint,
            right_endpoint,
            value,
        }
    }
}

impl<T> LeftT<Endpoint<T>> {
    pub fn into_right(self) -> RightT<Endpoint<T>> {
        let Left(x) = self;
        Right(x.invert())
    }
}

impl<T> RightT<Endpoint<T>> {
    pub fn into_left(self) -> LeftT<Endpoint<T>> {
        let Right(x) = self;
        Left(x.invert())
    }
}

// Left Left
impl<T> PartialOrd<LeftT<Endpoint<T>>> for LeftT<Endpoint<T>>
where
    T: PartialOrd,
{
    fn partial_cmp(&self, other: &LeftT<Endpoint<T>>) -> Option<Ordering> {
        let Left(ref a) = self;
        let Left(ref b) = other;
        use Endpoint::*;
        use Ordering::*;
        match a {
            Open(x) => match b {
                Open(y) => x.partial_cmp(y),
                Closed(y) => match x.partial_cmp(y).unwrap() {
                    Less => Some(Less),
                    Equal => Some(Greater),
                    Greater => Some(Greater),
                },
            },
            Closed(x) => match b {
                Open(y) => match x.partial_cmp(y).unwrap() {
                    Less => Some(Less),
                    Equal => Some(Less),
                    Greater => Some(Greater),
                },
                Closed(y) => x.partial_cmp(y),
            },
        }
    }
}

// Right Right
impl<T> PartialOrd<RightT<Endpoint<T>>> for RightT<Endpoint<T>>
where
    T: PartialOrd,
{
    fn partial_cmp(&self, other: &RightT<Endpoint<T>>) -> Option<Ordering> {
        let Right(ref a) = self;
        let Right(ref b) = other;
        use Endpoint::*;
        use Ordering::*;
        match a {
            Open(x) => match b {
                Open(y) => x.partial_cmp(y),
                Closed(y) => match x.partial_cmp(y).unwrap() {
                    Less => Some(Less),
                    Equal => Some(Less),
                    Greater => Some(Greater),
                },
            },
            Closed(x) => match b {
                Open(y) => match x.partial_cmp(y).unwrap() {
                    Less => Some(Less),
                    Equal => Some(Greater),
                    Greater => Some(Greater),
                },
                Closed(y) => x.partial_cmp(y),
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
                // L ==  R only when both are close
                a.is_close() // b is also close here
            }
        }
    }
}

impl<T> PartialOrd<LeftT<Endpoint<T>>> for RightT<Endpoint<T>>
where
    T: PartialOrd,
{
    fn partial_cmp(&self, other: &LeftT<Endpoint<T>>) -> Option<Ordering> {
        let Right(ref a) = self;
        let Left(ref b) = other;
        use Endpoint::*;
        use Ordering::*;
        match a.unwrap_ref().partial_cmp(b.unwrap_ref()).unwrap() {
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

impl<T> PartialEq<RightT<Endpoint<T>>> for LeftT<Endpoint<T>>
where
    T: PartialEq,
{
    fn eq(&self, other: &RightT<Endpoint<T>>) -> bool {
        !other.eq(self)
    }
}

impl<T> PartialOrd<RightT<Endpoint<T>>> for LeftT<Endpoint<T>>
where
    T: PartialOrd,
{
    fn partial_cmp(&self, other: &RightT<Endpoint<T>>) -> Option<Ordering> {
        use Ordering::*;
        match other.partial_cmp(self).unwrap() {
            Less => Some(Greater),
            Equal => Some(Equal),
            Greater => Some(Less),
        }
    }
}

/*
impl>'a,E>  LR<Endpoint<E>> {
    get_ref(&self) -> &'a E {

    }
}
*/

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

pub trait IntervalSetX<'a> {
    type Position;
    type Value: 'a;
    fn peek_head(&'a self) -> Option<IntervalX<Self::Position, Self::Value>>;
    fn forward(&mut self, pos: LeftT<Endpoint<Self::Position>>);
}

struct IntervalSetSingleX<T, V> {
    v: IntervalX<T, V>,
    pos: Option<LeftT<Endpoint<T>>>,
}

impl<'a, T, V> IntervalSetX<'a> for IntervalSetSingleX<T, V>
where
    T: Clone + PartialOrd,
    V: 'a,
{
    type Position = T;
    type Value = &'a V;
    fn peek_head(&'a self) -> Option<IntervalX<T, &'a V>> {
        Some(IntervalX::new_lr(
            self.v.left(),
            self.v.right(),
            &self.v.value,
        ))
    }
    fn forward(&mut self, pos: LeftT<Endpoint<Self::Position>>) {
        assert!(self.pos.is_none() || (self.pos.clone().unwrap() <= pos));
        self.pos = Some(pos);
    }
}

pub struct IntervalSetXOr<Ia, Ib> {
    i_a: Ia,
    i_b: Ib,
}

impl<'a, Ia, Ib, T> IntervalSetX<'a> for IntervalSetXOr<Ia, Ib>
where
    Ia: IntervalSetX<'a, Position = T>,
    Ib: IntervalSetX<'a, Position = T>,
    T: PartialOrd + Clone,
{
    type Position = T;
    type Value = (Option<Ia::Value>, Option<Ib::Value>);
    fn peek_head(&'a self) -> Option<IntervalX<Self::Position, Self::Value>> {
        //self.i_a.peek_head()
        let ha = self.i_a.peek_head();
        let hb = self.i_b.peek_head();
        match ha {
            None => match hb {
                None => None,
                Some(b) => Some(IntervalX::new_lr(
                    b.left(),
                    b.right(),
                    (None, Some(b.value)),
                )),
            },
            Some(a) => match hb {
                None => Some(IntervalX::new_lr(
                    a.left(),
                    a.right(),
                    (Some(a.value), None),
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
                                Some(IntervalX::new_lr(al, ar, (Some(a.value), None)))
                            } else {
                                Some(IntervalX::new_lr(
                                    al,
                                    bl.into_right(),
                                    (Some(a.value), None),
                                ))
                            }
                        }
                        Equal => {
                            if ar <= br {
                                Some(IntervalX::new_lr(al, ar, (Some(a.value), Some(b.value))))
                            } else {
                                Some(IntervalX::new_lr(al, br, (Some(a.value), Some(b.value))))
                            }
                        }
                        Greater => {
                            if br <= al {
                                Some(IntervalX::new_lr(bl, br, (None, Some(b.value))))
                            } else {
                                Some(IntervalX::new_lr(
                                    bl,
                                    al.into_right(),
                                    (None, Some(b.value)),
                                ))
                            }
                        }
                    }
                }
            },
        }
    }
    fn forward(&mut self, pos: LeftT<Endpoint<Self::Position>>) {
        self.i_a.forward(pos.clone());
        self.i_b.forward(pos);
    }
}

struct IntervalSetMapInterval<It, T, F, Out> {
    it: It,
    fun: F,
    pos: Option<LeftT<Endpoint<T>>>,
    _out: PhantomData<Out>,
}

impl<'a, It, T, F, Out> IntervalSetMapInterval<It, T, F, Out>
where
    It: IntervalSetX<'a, Position = T>,
    F: Fn(It::Value) -> Out,
    T: Clone,
{
    pub fn next_one(&'a mut self) -> Option<Out> {
        if let Some(x) = self.pos.clone() {
            self.it.forward(x);
        }
        let h = self.it.peek_head();
        match h {
            None => None,
            Some(i) => {
                self.pos = Some(i.right().into_left());
                Some((self.fun)(i.value))
            }
        }
    }
}

trait MyIterator {
    type Item;
    fn my_next_mut(&mut self) -> Option<Self::Item>;
}

impl<'a, V, T, F, Out: Copy> MyIterator
    for IntervalSetMapInterval<IntervalSetSingleX<T, V>, T, F, Out>
where
    T: Clone + PartialOrd,
    F: Fn(&V) -> Out,
    Self: 'a,
    V: 'a,
{
    type Item = Out;
    fn my_next_mut(&mut self) -> Option<Out> {
        self.next_one()
    }
}

impl<'a, V, T, F, Out: Copy> Iterator
    for IntervalSetMapInterval<IntervalSetSingleX<T, V>, T, F, Out>
where
    T: Clone + PartialOrd,
    F: Fn(&V) -> Out,
    Self: 'a,
    V: 'a,
{
    type Item = Out;
    fn next(&mut self) -> Option<Out> {
        self.next_one()
    }
}
