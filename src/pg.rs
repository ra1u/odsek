#[derive(Clone)]
pub struct MyRef<'a, V> {
    _r: &'a V,
}

pub struct MyValueAndRef<'a, V, F> {
    myref: MyRef<'a, V>,
    myfun: F,
    countr: i64, // this is just mutable counter
}

trait PeekMyRef<'a> {
    type Value;
    fn peek(&mut self) -> Self::Value;
}

trait MutMyRef {
    type Out;
    fn mut_val(&mut self) -> Self::Out;
}

impl<'a, V, F> PeekMyRef<'a> for MyValueAndRef<'a, V, F>
where
    V: Clone,
{
    type Value = MyRef<'a, V>;
    fn peek(&mut self) -> Self::Value {
        self.myref.clone()
    }
}

impl<'a, V, F> MutMyRef for MyValueAndRef<'a, V, F>
where
    F: Copy,
{
    type Out = F;
    fn mut_val(&mut self) -> F {
        self.countr += 1;
        self.myfun
    }
}

trait MyIterator {
    type Item;
    fn my_next_mut(&mut self) -> Option<Self::Item>;
}

struct MyIteratorStruct<I> {
    iterator: I,
}

impl<'a, I, F, OutVal> MyIterator for MyIteratorStruct<I>
where
    I: PeekMyRef<'a>,
    I: MutMyRef<Out = F>,
    F: Fn(<I as PeekMyRef<'_>>::Value) -> OutVal,
{
    type Item = OutVal;
    fn my_next_mut(&mut self) -> Option<Self::Item> {
        let i = &mut self.iterator;
        let _k = i.peek();
        None
    }
}

impl<'a, V, F, Out> MyValueAndRef<'a, V, F>
where
    F: Fn(MyRef<'a, V>) -> Out,
    V: Clone,
{
    pub fn apply(&mut self) -> Out {
        self.countr += 1;
        (self.myfun)(self.myref.clone())
    }
}
/*
*/
