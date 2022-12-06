struct Or<A, B> {
    a: A,
    b: B,
}

struct Pure<T> {
    val: T,
}

trait GetRef<'a> {
    type Result;
    fn get_ref(&'a self) -> Self::Result;
}

impl<'a, A, B> GetRef<'a> for Or<A, B>
//where
//    F: Fn(&A, &B) -> R,
where
    A: 'a + GetRef<'a>,
    B: 'a + GetRef<'a>,
{
    type Result = (A::Result, B::Result);
    fn get_ref(&'a self) -> Self::Result {
        (self.a.get_ref(), self.b.get_ref())
    }
}

impl<'a, T> GetRef<'a> for Pure<T>
where
    T: 'a,
{
    type Result = &'a T;
    fn get_ref(&'a self) -> Self::Result {
        &self.val
    }
}

impl<A, B> Or<A, B> {
    fn new(a: A, b: B) -> Self {
        Or { a, b }
    }
    fn merge<'a, In, Out, F>(&'a self, fun: F) -> Out
    where
        F: Fn(In) -> Out,
        Or<A, B>: GetRef<'a, Result = In>,
    {
        (fun)(self.get_ref())
    }
}

pub fn testy() {
    let pa = Pure { val: 1 };
    let pb = Pure { val: 2 };
    let pc = Pure { val: 3 };
    let oab = Or { a: pa, b: pb };
    let oabc = Or { a: oab, b: pc };
    fn mf(t: ((&i32, &i32), &i32)) -> i32 {
        let ((a, b), c) = t;
        a + b + c
    }
    let r = oabc.merge(mf);
    println!("{}", r);

    let pa = Pure { val: 1 };
    let pb = Pure { val: 2 };
    let pc = Pure { val: 3 };

    let r = Or::new(Or::new(pa, pb), pc).merge(|((a, b), c)| a * 100 + b * 10 + c);
    println!("{}", r);
}
