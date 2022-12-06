#[cfg(test)]
mod tests {
    use interval::{Endpoint, Interval, IntervalSetOr};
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
        let r = IntervalSetOr::new(ai, bi, merge);
        r.collect()
    }

    #[test]
    fn interval_overlaps() {
        use interval::Endpoint::*;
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
        let v1 = vec![ni(&c1, &c1, &tf), ni(&o1, &o2, &tt), ni(&c2, &c2, &tf)];
        assert_eq!(i1, v1);

        let i1 = iter_or_gen((&o1, &o2), (&c1, &c2));
        let v1 = vec![ni(&c1, &c1, &ft), ni(&o1, &o2, &tt), ni(&c2, &c2, &ft)];
        assert_eq!(i1, v1);

        // ([)]
        let i1 = iter_or_gen((&c1, &o2), (&o1, &c2));
        let v1 = vec![ni(&c1, &c1, &tf), ni(&o1, &o2, &tt), ni(&c2, &c2, &ft)];
        assert_eq!(i1, v1);

        let i1 = iter_or_gen((&o1, &c2), (&c1, &o2));
        let v1 = vec![ni(&c1, &c1, &ft), ni(&o1, &o2, &tt), ni(&c2, &c2, &tf)];
        assert_eq!(i1, v1);

        // ()[]
        let i1 = iter_or_gen((&c1, &c1), (&o1, &o2));
        let v1 = vec![ni(&c1, &c1, &tf), ni(&o1, &o2, &ft)];
        assert_eq!(i1, v1);

        let i1 = iter_or_gen((&o1, &o2), (&c1, &c1));
        let v1 = vec![ni(&c1, &c1, &ft), ni(&o1, &o2, &tf)];
        assert_eq!(i1, v1);

        // ()[]
        let i1 = iter_or_gen((&c2, &c2), (&o1, &o2));
        let v1 = vec![ni(&o1, &o2, &ft), ni(&c2, &c2, &tf)];
        assert_eq!(i1, v1);

        let i1 = iter_or_gen((&o1, &o2), (&c2, &c2));
        let v1 = vec![ni(&o1, &o2, &tf), ni(&c2, &c2, &ft)];
        assert_eq!(i1, v1);
    }

    #[test]
    fn test_compile() {
        use interval::IntervalSet;
        use interval::IntoIntervalSet;
        let ita = Interval::new_open_closed(1, 3, ()).into_interval_set();
        let itb = Interval::new_open_closed(2, 4, ()).into_interval_set();

        fn fun(a: Option<&()>, b: Option<&()>) -> Option<u32> {
            let mut r = 0;
            if a.is_some() {
                r += 1;
            }
            if b.is_some() {
                r += 1;
            }
            if r > 0 {
                Some(r)
            } else {
                None
            }
        }

        let mut itor = IntervalSetOr::new(ita, itb, fun);
        itor.next_interval();
    }
}
