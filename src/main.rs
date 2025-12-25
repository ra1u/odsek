use std::path::Iter;

use interval::EndpointOC::*;
use interval::*;
//use interval::intervals::*;

pub fn main_1() {
    let ia = Interval::new(Closed(1), Closed(5), ());
    let left = ia.left();
    let r = left.into_right();
    let cmp = r < r;

    let ia = Interval::new(Closed(1), Closed(5), ());
    let mut ia = IntervalsSingle::new(ia);

    let h = ia.peek_head();
    println!("YYY {:?}", h);

    for i in ia.into_iter() {
        println!("XXX {:?}", i);
    }
}

fn require_endpoint_bounds<E>()
where
    LeftT<E>: PartialOrd<LeftT<E>>,
    LeftT<E>: PartialOrd<RightT<E>>,
    RightT<E>: PartialOrd<LeftT<E>>,
    RightT<E>: PartialOrd<RightT<E>>,
{
}


fn require_test<E>()
where
    E: Clone + EndpointToggle
{
}

fn require_test2<Ia, Ib, E> (_ : &IntervalsOr<Ia, Ib>)
where
    Ia: Intervals<Endpoint = E>,
    Ib: Intervals<Endpoint = E>,
    E: Clone + EndpointToggle,
    LeftT<E>: PartialOrd<LeftT<E>>,
    LeftT<E>: PartialOrd<RightT<E>>,
    RightT<E>: PartialOrd<LeftT<E>>,
    RightT<E>: PartialOrd<RightT<E>>,
    Ia::Value: Copy,
    Ib::Value: Copy,
{
}

pub fn main_6() {
    let ia = Interval::new(Closed(1), Closed(5), ());
    let ib = Interval::new(Closed(2), Closed(8), ());

    let ia = IntervalsSingle::new(ia);
    let ib = IntervalsSingle::new(ib);

    let mut iab = ib | ia;

    type IAB =
        IntervalsOr<IntervalsSingle<EndpointOC<i32>, ()>, IntervalsSingle<EndpointOC<i32>, ()>>;
    //let iabi : <IAB as Iterator> = iab;

    //let h = iab.peek_head();
    
    require_endpoint_bounds::<EndpointOC<i32>>();
    require_test::<EndpointOC<i32>>();
    require_test2(&iab);
    //iab.into_iter();
     
    for i in iab.into_iter() {
        println!("{:?}", i);
    }
}

pub fn main() {
    //testy()
    //main_3()
    //main_4()
    //main_5()
    main_1();
    main_6()
}
