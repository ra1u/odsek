use crate::interval::*;

pub trait Intervals {
    type Endpoint;
    type Value;
    fn peek_head(&mut self) -> Option<Interval<Self::Endpoint, Self::Value>>;
    fn forward(&mut self, pos: LeftT<Self::Endpoint>);

}

/////////////////////
pub trait InIntervalsMap: Sized {
    type Endpoint;
    fn map<F>(self, fun: F) -> IntervalsMap<Self, Self::Endpoint, F>;
}

impl<I> InIntervalsMap for I
where
    I: Intervals + Sized,
    I::Endpoint: Clone + EndpointToggle,
{
    type Endpoint = <I as Intervals>::Endpoint;
    fn map<F>(self, fun: F) -> IntervalsMap<Self, Self::Endpoint, F>
    where
        Self: Sized,
    {
        IntervalsMap {
            it: self,
            fun,
            pos: None,
        }
    }
}

/////////////////////
pub struct IntervalsSingle<E, V> {
    v: Interval<E, V>,
    pos: Option<LeftT<E>>,
}

impl<E, V> IntervalsSingle<E, V> {
    pub fn new(v: Interval<E, V>) -> Self {
        Self { v, pos: None }
    }
}

impl<E, V> Intervals for IntervalsSingle<E, V>
where
    E: Clone,
    LeftT<E>: PartialOrd<LeftT<E>>,
    LeftT<E>: PartialOrd<RightT<E>>,
    V: Copy,
{
    type Endpoint = E;
    type Value = V;
    fn peek_head(&mut self) -> Option<Interval<E, V>> {
        let pos = self.pos.clone().unwrap_or(self.v.left());
        let v_left = self.v.left();
        let left = if v_left <= pos { pos } else { self.v.left() };
        if left <= self.v.right() {
            Some(Interval::new_lr(left, self.v.right(), self.v.value()))
        } else {
            None
        }
    }
    fn forward(&mut self, pos: LeftT<E>) {
        assert!(self.pos.is_none() || (self.pos.clone().unwrap() <= pos));
        self.pos = Some(pos);
    }
}

pub struct IntervalsMap<It, E, F> {
    it: It,
    fun: F,
    pos: Option<LeftT<E>>,
}

impl<It, E, F, Out> Intervals for IntervalsMap<It, E, F>
where
    It: Intervals<Endpoint = E>,
    F: Fn(&It::Value) -> Out,
    E: Clone,
    It::Value: Copy,
{
    type Endpoint = E;
    type Value = Out;
    fn peek_head(&mut self) -> Option<Interval<E, Out>> {
        let v = self.it.peek_head()?;
        Some(Interval::new_lr(
            v.left(),
            v.right(),
            (self.fun)(&v.value()),
        ))
    }
    fn forward(&mut self, pos: LeftT<E>) {
        self.it.forward(pos.clone());
        self.pos = Some(pos);
    }
}
