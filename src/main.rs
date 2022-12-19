use interval::Endpoint::*;
use interval::*;
//use interval::intervals::*;

pub fn main_6() {
    let ia = Interval::new(Closed(1), Closed(5), ());
    let ib = Interval::new(Closed(2), Closed(8), ());

    let ia = IntervalsSingle::new(ia);
    let ib = IntervalsSingle::new(ib);

    let iab = ib | ia;

    for i in iab.into_iter() {
        println!("{:?}", i);
    }
}

pub fn main() {
    //testy()
    //main_3()
    //main_4()
    //main_5()
    main_6()
}
