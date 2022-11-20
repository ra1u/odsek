use interval::interval::{Interval, IntervalSetOr, IntervalSetIterT};
use rand::prelude::*;

fn mainy() {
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

pub fn mainx() {
    let ai = Interval::new_open_open(1, 8, ());
    let bi = Interval::new_open_open(3, 5, ());
    let asing = ai.iter();
    let bsing = bi.iter();
    fn merge(a: Option<&()>, b: Option<&()>) -> Option<(bool, bool)> {
        Some((a.is_some(), b.is_some()))
    }
    /*
    let x = IntervalSetOr::new(bsing, asing, merge);
    for i in x {
        println!("{:?}", i);
    }
    */
    println!("hey hey hey");
}

pub fn main() {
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

    
    let ior = IntervalSetOr::new(ia.into_interval(), ib.into_interval(), merge);

    for i in ior {
        println!("{:?}", i);
    }
    
}
