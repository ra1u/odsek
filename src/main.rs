use std::path::Iter;

use interval::EndpointSymetric::*;
use interval::*;
use interval::EndpointOC::*;
use interval::*;


fn xsize<T>(_ : &T) -> usize {
    std::mem::size_of::<T>()
}

pub fn main_6() {

    let ia = Interval::new(Closed(1), Closed(5), ());
    println!("{:?} {}", ia, xsize(&ia));

    let ix = Interval::new(Ep(1), Ep(5), ());
    println!("{:?} {}", ix, xsize(&ix));

    let ia = Interval::new(Closed(1), Closed(5), ());
    let ib = Interval::new(Closed(2), Closed(8), ());

    let ia = IntervalsSingle::new(ia);
    let ib = IntervalsSingle::new(ib);

    let iab = ib & ia;


    for i in iab.into_iter() {
        println!("{:?}", i);
    }
}



pub fn main() {
    main_6()
}
