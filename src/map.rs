use crate::{EndpointToggle, Interval, Intervals, LeftT};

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
    fn head(&mut self, pos:  Option<LeftT<Self::Endpoint>>) -> Option<Interval<E, Out>> {
        let v = self.it.head(pos);
        match v {
            Some(i) => Some(Interval::new_lr(
                i.left(),
                i.right(),
                (self.fun)(&i.value()),
            )),
            None => None,
        }
    }
}
