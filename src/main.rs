use interval::interval::{Interval, IntervaltorOr};
use rand::prelude::*;

fn main() {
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
    let x = IntervaltorOr::new(bsing, asing, merge);
    for i in x {
        println!("{:?}", i);
    }
    println!("hey hey hey");
}

#[cfg(test)]
mod tests {
    use interval::interval::{Endpoint, Interval, IntervaltorOr};
    fn ni<T, V>(left: &Endpoint<T>, right: &Endpoint<T>, value: &V) -> Interval<T, V>
    where
        T: Clone,
        V: Clone,
    {
        Interval::new(left.clone(), right.clone(), value.clone())
    }

    fn merge(a: Option<&()>, b: Option<&()>) -> Option<(bool, bool)> {
        Some((a.is_some(), b.is_some()))
    }

    fn iter_or_gen(
        ia: (&Endpoint<i32>, &Endpoint<i32>),
        ib: (&Endpoint<i32>, &Endpoint<i32>),
    ) -> Vec<Interval<i32, (bool, bool)>> {
        let ai = Interval::new(ia.0.clone(), ia.1.clone(), ()).iter();
        let bi = Interval::new(ib.0.clone(), ib.1.clone(), ()).iter();
        let r = IntervaltorOr::new(ai, bi, merge);
        r.collect()
    }

    #[test]
    fn interval_overlaps() {
        use interval::interval::Endpoint::*;
        for p1 in [Open(1), Closed(1)] {
            for p2 in [Closed(2), Open(2)] {
                for p3 in [Open(3), Closed(3)] {
                    for p4 in [Open(4), Closed(4)] {
                        let tf = (true, false);
                        let ft = (false, true);
                        let tt = (true, true);

                        // () []
                        let i1 = iter_or_gen((&p1, &p2), (&p3, &p4));
                        let v1 = vec![ni(&p1, &p2, &tf), ni(&p3, &p4, &ft)];
                        assert_eq!(i1, v1);

                        let i1 = iter_or_gen((&p3, &p4), (&p1, &p2));
                        let v1 = vec![ni(&p1, &p2, &ft), ni(&p3, &p4, &tf)];
                        assert_eq!(i1, v1);

                        // ([)]
                        let i1 = iter_or_gen((&p1, &p3), (&p2, &p4));
                        let v1 = vec![
                            ni(&p1, &p2.not(), &tf),
                            ni(&p2, &p3, &tt),
                            ni(&p3.not(), &p4, &ft),
                        ];
                        assert_eq!(i1, v1);

                        let i1 = iter_or_gen((&p2, &p4), (&p1, &p3));
                        let v1 = vec![
                            ni(&p1, &p2.not(), &ft),
                            ni(&p2, &p3, &tt),
                            ni(&p3.not(), &p4, &tf),
                        ];
                        assert_eq!(i1, v1);

                        // ([])
                        let i1 = iter_or_gen((&p1, &p3), (&p2, &p4));
                        let v1 = vec![
                            ni(&p1, &p2.not(), &tf),
                            ni(&p2, &p3, &tt),
                            ni(&p3.not(), &p4, &ft),
                        ];
                        assert_eq!(i1, v1);

                        let i1 = iter_or_gen((&p2, &p4), (&p1, &p3));
                        let v1 = vec![
                            ni(&p1, &p2.not(), &ft),
                            ni(&p2, &p3, &tt),
                            ni(&p3.not(), &p4, &tf),
                        ];
                        assert_eq!(i1, v1);
                    }
                }
            }
        }
    }

	/*
    fn cc(a: i32, b: i32) -> Interval<i32, ()> {
        Interval::new_closed_closed(a, b, ())
    }

    fn co(a: i32, b: i32) -> Interval<i32, ()> {
        Interval::new_closed_open(a, b, ())
    }

    fn oc(a: i32, b: i32) -> Interval<i32, ()> {
        Interval::new_open_closed(a, b, ())
    }

    fn oo(a: i32, b: i32) -> Interval<i32, ()> {
        Interval::new_open_open(a, b, ())
    }
	*/

    #[test]
    fn interval_nearly_equal() {
        //let icc = cc(1,3);
        //let ico = co(1,3);
        //let ioc = oc(1,3);
        //let ioo = oo(1,3);
        let c1 = Endpoint::Closed(1);
        let o1 = Endpoint::Open(1);
        let c2 = Endpoint::Closed(2);
        let o2 = Endpoint::Open(2);

        let tf = (true, false);
        let ft = (false, true);
        let tt = (true, true);

		// ([])
        let i1 = iter_or_gen((&c1, &c2), (&o1, &o2));
        let v1 = vec![
            ni(&c1, &c1, &tf),
            ni(&o1, &o2, &tt),
            ni(&c2, &c2, &tf),
        ];
        assert_eq!(i1, v1);

        let i1 = iter_or_gen((&o1, &o2),(&c1, &c2));
        let v1 = vec![
            ni(&c1, &c1, &ft),
            ni(&o1, &o2, &tt),
            ni(&c2, &c2, &ft),
        ];
        assert_eq!(i1, v1);

		// ([)]
        let i1 = iter_or_gen((&c1, &o2), (&o1, &c2));
        let v1 = vec![
            ni(&c1, &c1, &tf),
            ni(&o1, &o2, &tt),
            ni(&c2, &c2, &ft),
        ];
        assert_eq!(i1, v1);

        let i1 = iter_or_gen((&o1, &c2),(&c1, &o2));
        let v1 = vec![
            ni(&c1, &c1, &ft),
            ni(&o1, &o2, &tt),
            ni(&c2, &c2, &tf),
        ];
        assert_eq!(i1, v1);

		// ()[]
        let i1 = iter_or_gen((&c1, &c1), (&o1, &o2));
        let v1 = vec![
            ni(&c1, &c1, &tf),
            ni(&o1, &o2, &ft),
        ];
        assert_eq!(i1, v1);
		
        let i1 = iter_or_gen((&o1, &o2), (&c1, &c1));
        let v1 = vec![
            ni(&c1, &c1, &ft),
            ni(&o1, &o2, &tf),
        ];
        assert_eq!(i1, v1);
		

		// ()[]
        let i1 = iter_or_gen((&c2, &c2), (&o1, &o2));
        let v1 = vec![
            ni(&o1, &o2, &ft),
            ni(&c2, &c2, &tf),
        ];
        assert_eq!(i1, v1);
		
        let i1 = iter_or_gen((&o1, &o2), (&c2, &c2));
        let v1 = vec![
            ni(&o1, &o2, &tf),
            ni(&c2, &c2, &ft),
        ];
        assert_eq!(i1, v1);
    }
}
