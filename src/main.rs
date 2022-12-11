//use interval::testy;
use interval::{Interval, IntervalSetOr, IntoIntervalSet};
use rand::prelude::*;

use interval::interval3::{
    Endpoint, IntervalSetMapX, IntervalSetSingleX, IntervalSetXOr, IntervalX,
};

pub fn main_1() {
    let mut rng = thread_rng();
    let a: i32 = 0;
    let b: i32 = 1000;
    let distr = rand::distributions::Uniform::new_inclusive(a, b);
    let mut min = b;
    let mut max = a;
    for _ in 0..(b - a) * 100 {
        let r = rng.sample(distr);
        //println!("{}",r);
        assert!(r >= a);
        assert!(r <= b);
        min = std::cmp::min(min, r);
        max = std::cmp::max(max, r);
    }
    assert_eq!(min, a);
    assert_eq!(max, b);
}

pub fn main_2() {
    let ai = Interval::new_open_open(1, 8, ());
    let bi = Interval::new_open_open(3, 5, ());
    let asing = ai.iter();
    let bsing = bi.iter();
    fn merge(a: Option<&()>, b: Option<&()>) -> Option<(bool, bool)> {
        Some((a.is_some(), b.is_some()))
    }

    let x = IntervalSetOr::new(bsing.into_interval_set(), asing.into_interval_set(), merge);
    for i in x {
        println!("{:?}", i);
    }
    println!("hey hey hey");
}

pub fn main_3() {
    let ai = Interval::new_open_open(1, 8, ());
    let bi = Interval::new_open_open(3, 5, ());
    let mut va = Vec::new();
    let mut vb = Vec::new();
    va.push(ai);
    vb.push(bi);
    fn merge(a: Option<&()>, b: Option<&()>) -> Option<(bool, bool)> {
        Some((a.is_some(), b.is_some()))
    }
    let ia = va.into_iter();
    let ib = vb.into_iter();
    //let ia = Box::<Intervaltor<Position = i32,Value = (), Item = Interval<i32, ()>>>::new(va);

    let ior = IntervalSetOr::new(ia.into_interval_set(), ib.into_interval_set(), merge);

    for i in ior {
        println!("{:?}", i);
    }
}

pub fn main_4() {
    let itr1 = IntervalX::new(Endpoint::Open(1), Endpoint::Open(8), ());
    let itr12 = IntervalX::new(Endpoint::Open(3), Endpoint::Open(5), ());
    let its1 = IntervalSetSingleX::new(itr1);
    let its2 = IntervalSetSingleX::new(itr12);
    let isor = IntervalSetXOr::new(its1, its2);
    let im = isor.map_interval(|(a, b)| (a.clone(), b.clone()));
    //let ix = im.next_one();

    for i in im {
        println!("{:?}", i);
    }
}

pub fn main_5() {
    let va = 5;
    let itr1 = IntervalX::new(Endpoint::Open(1), Endpoint::Open(8), &va);
    let vb = 8;
    let itr2 = IntervalX::new(Endpoint::Open(3), Endpoint::Open(5), &vb);
    let its1 = IntervalSetSingleX::new(itr1);
    let its2 = IntervalSetSingleX::new(itr2);
    let isor = IntervalSetXOr::new(its1, its2);
    let im = isor.map_interval(|i| i.clone());
    for i in im {
        println!("{:?}", i);
    }
}

pub fn main_6() {
    use interval::interval0::Endpoint::*;
    use interval::interval0::Interval;
    use interval::intervals::*;
    use interval::or::*;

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
