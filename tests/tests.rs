#[cfg(test)]
mod tests {

    use interval::EndpointOC::*;
    use interval::*;

    fn ni<T, V>(
        left: &EndpointOC<T>,
        right: &EndpointOC<T>,
        value: &V,
    ) -> Interval<EndpointOC<T>, V>
    where
        T: Clone,
        V: Clone,
    {
        Interval::new(left.clone(), right.clone(), value.clone())
    }

    fn merge((a, b): &(Option<()>, Option<()>)) -> (bool, bool) {
        (a.is_some(), b.is_some())
    }

    // apply or(|) over two intervals
    fn iter_or_gen(
        ia: (&EndpointOC<i32>, &EndpointOC<i32>),
        ib: (&EndpointOC<i32>, &EndpointOC<i32>),
    ) -> Vec<Interval<EndpointOC<i32>, (bool, bool)>> {
        let ai = Interval::new(ia.0.clone(), ia.1.clone(), ());
        let bi = Interval::new(ib.0.clone(), ib.1.clone(), ());
        let ai = IntervalsSingle::new(ai);
        let bi = IntervalsSingle::new(bi);
        (ai | bi).map(merge).into_iter().collect()
    }

    #[test]
    fn or_test() {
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
                            ni(&p1, &p2.toggle_ref(), &tf),
                            ni(&p2, &p3, &tt),
                            ni(&p3.toggle_ref(), &p4, &ft),
                        ];

                        assert_eq!(i1, v1);

                        let i1 = iter_or_gen((&p2, &p4), (&p1, &p3));
                        let v1 = vec![
                            ni(&p1, &p2.toggle_ref(), &ft),
                            ni(&p2, &p3, &tt),
                            ni(&p3.toggle_ref(), &p4, &tf),
                        ];
                        assert_eq!(i1, v1);

                        // ([])
                        let i1 = iter_or_gen((&p1, &p3), (&p2, &p4));
                        let v1 = vec![
                            ni(&p1, &p2.toggle_ref(), &tf),
                            ni(&p2, &p3, &tt),
                            ni(&p3.toggle_ref(), &p4, &ft),
                        ];
                        assert_eq!(i1, v1);

                        let i1 = iter_or_gen((&p2, &p4), (&p1, &p3));
                        let v1 = vec![
                            ni(&p1, &p2.toggle_ref(), &ft),
                            ni(&p2, &p3, &tt),
                            ni(&p3.toggle_ref(), &p4, &tf),
                        ];
                        assert_eq!(i1, v1);
                    }
                }
            }
        }
    }

    #[test]
    fn or_nearly_equal() {
        let c1 = Closed(1);
        let o1 = Open(1);
        let c2 = Closed(2);
        let o2 = Open(2);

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

    // apply and(&) over two intervals
    fn iter_and_gen(
        ia: (&EndpointOC<i32>, &EndpointOC<i32>),
        ib: (&EndpointOC<i32>, &EndpointOC<i32>),
    ) -> Vec<Interval<EndpointOC<i32>, ((), ())>> {
        let ai = Interval::new(ia.0.clone(), ia.1.clone(), ());
        let bi = Interval::new(ib.0.clone(), ib.1.clone(), ());
        let ai = IntervalsSingle::new(ai);
        let bi = IntervalsSingle::new(bi);
        (ai & bi).into_iter().collect()
    }

    #[test]
    fn and_test() {
        for p1 in [Open(1), Closed(1)] {
            for p2 in [Closed(2), Open(2)] {
                for p3 in [Open(3), Closed(3)] {
                    for p4 in [Open(4), Closed(4)] {
                        let tt = ((), ());

                        // () []
                        let i1 = iter_and_gen((&p1, &p2), (&p3, &p4));
                        let v1 = vec![];
                        assert_eq!(i1, v1);

                        let i1 = iter_and_gen((&p3, &p4), (&p1, &p2));
                        let v1 = vec![];
                        assert_eq!(i1, v1);

                        // ([)]
                        let i1 = iter_and_gen((&p1, &p3), (&p2, &p4));
                        let v1 = vec![ni(&p2, &p3, &tt)];
                        assert_eq!(i1, v1);

                        let i1 = iter_and_gen((&p2, &p4), (&p1, &p3));
                        let v1 = vec![ni(&p2, &p3, &tt)];
                        assert_eq!(i1, v1);

                        // ([])
                        let i1 = iter_and_gen((&p1, &p3), (&p2, &p4));
                        let v1 = vec![ni(&p2, &p3, &tt)];
                        assert_eq!(i1, v1);

                        let i1 = iter_and_gen((&p2, &p4), (&p1, &p3));
                        let v1 = vec![ni(&p2, &p3, &tt)];
                        assert_eq!(i1, v1);
                    }
                }
            }
        }
    }

    #[test]
    fn and_nearly_equal() {
        let c1 = Closed(1);
        let o1 = Open(1);
        let c2 = Closed(2);
        let o2 = Open(2);

        let tt = ((), ());

        // ([])
        let i1 = iter_and_gen((&c1, &c2), (&o1, &o2));
        let v1 = vec![ni(&o1, &o2, &tt)];
        assert_eq!(i1, v1);

        let i1 = iter_and_gen((&o1, &o2), (&c1, &c2));
        let v1 = vec![ni(&o1, &o2, &tt)];
        assert_eq!(i1, v1);

        // ([)]
        let i1 = iter_and_gen((&c1, &o2), (&o1, &c2));
        let v1 = vec![ni(&o1, &o2, &tt)];
        assert_eq!(i1, v1);

        let i1 = iter_and_gen((&o1, &c2), (&c1, &o2));
        let v1 = vec![ni(&o1, &o2, &tt)];
        assert_eq!(i1, v1);

        // ()[]
        let i1 = iter_and_gen((&c1, &c1), (&o1, &o2));
        let v1 = vec![];
        assert_eq!(i1, v1);

        let i1 = iter_and_gen((&o1, &o2), (&c1, &c1));
        let v1 = vec![];
        assert_eq!(i1, v1);

        // ()[]
        let i1 = iter_and_gen((&c2, &c2), (&o1, &o2));
        let v1 = vec![];
        assert_eq!(i1, v1);

        let i1 = iter_and_gen((&o1, &o2), (&c2, &c2));
        let v1 = vec![];
        assert_eq!(i1, v1);

        // points
        let i1 = iter_and_gen((&o1, &c2), (&c2, &c2));
        let v1 = vec![ni(&c2, &c2, &tt)];
        assert_eq!(i1, v1);
    }

    #[test]
    fn test_and_vec() {
        fn cc<T>(a: i32, b: i32, v: T) -> Interval<EndpointOC<i32>, T> {
            Interval::new(EndpointOC::Closed(a), EndpointOC::Closed(b), v)
        }
        // create open interval (a,b) conating value s
        fn oo<T>(a: i32, b: i32, v: T) -> Interval<EndpointOC<i32>, T> {
            Interval::new(EndpointOC::Open(a), EndpointOC::Open(b), v)
        }
        // create half-open interval [a,b) conating value s
        fn co<T>(a: i32, b: i32, v: T) -> Interval<EndpointOC<i32>, T> {
            Interval::new(EndpointOC::Closed(a), EndpointOC::Open(b), v)
        }
        // create half-open interval (a,b] conating value s
        fn oc<T>(a: i32, b: i32, v: T) -> Interval<EndpointOC<i32>, T> {
            Interval::new(EndpointOC::Open(a), EndpointOC::Closed(b), v)
        }

        // create 2 vectors of intervals
        let va = vec![cc(1, 3, "A1"), co(4, 7, "A2"), oc(9, 11, "A3")];
        let vb = vec![oo(2, 6, "B1"), cc(6, 12, "B2"), cc(12, 14, "B3")];

        // convert vectors into intervals
        let ia = IntervalsFromArray::new(va.as_slice());
        let ib = IntervalsFromArray::new(vb.as_slice());

        let ic = ia & ib;

        //let ich = ic.head(None);

        // convert into vector of intervals
        let vc = ic.into_iter().collect::<Vec<_>>();

        // check result
        assert_eq!(
            vc,
            vec!(
                oc(2, 3, ("A1", "B1")),
                co(4, 6, ("A2", "B1")),
                co(6, 7, ("A2", "B2")),
                oc(9, 11, ("A3", "B2")),
            )
        );
    }

    #[test]
    fn test_and_vec_ref() {
        fn cc<T>(a: i32, b: i32, v: T) -> Interval<EndpointOC<i32>, T> {
            Interval::new(EndpointOC::Closed(a), EndpointOC::Closed(b), v)
        }
        // create open interval (a,b) conating value s
        fn oo<T>(a: i32, b: i32, v: T) -> Interval<EndpointOC<i32>, T> {
            Interval::new(EndpointOC::Open(a), EndpointOC::Open(b), v)
        }
        // create half-open interval [a,b) conating value s
        fn co<T>(a: i32, b: i32, v: T) -> Interval<EndpointOC<i32>, T> {
            Interval::new(EndpointOC::Closed(a), EndpointOC::Open(b), v)
        }
        // create half-open interval (a,b] conating value s
        fn oc<T>(a: i32, b: i32, v: T) -> Interval<EndpointOC<i32>, T> {
            Interval::new(EndpointOC::Open(a), EndpointOC::Closed(b), v)
        }

        // create 2 vectors of intervals
        let va = vec![cc(1, 3, "A1"), co(4, 7, "A2"), oc(9, 11, "A3")];
        let vb = vec![oo(2, 6, "B1"), cc(6, 12, "B2"), cc(12, 14, "B3")];

        // convert vectors into intervals
        let ia = IntervalsFromArray::new(va.as_slice());
        let ib = IntervalsFromArray::new(vb.as_slice());

        // compose two intervals applying union operation
        let ic = ia & ib;
        // convert into vector of intervals
        let vc = ic.into_iter().collect::<Vec<_>>();

        // check result
        assert_eq!(
            vc,
            vec!(
                oc(2, 3, ("A1", "B1")),
                co(4, 6, ("A2", "B1")),
                co(6, 7, ("A2", "B2")),
                oc(9, 11, ("A3", "B2")),
            )
        );
    }
}
