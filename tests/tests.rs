#[cfg(test)]
mod tests {
    //use interval::or::*;
    use core::cmp::Ordering;
    use core::cmp::PartialEq;
    use core::cmp::PartialOrd;

    use interval::EndpointOC::*;
    use interval::LeftT::*;
    use interval::RightT::*;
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

    /// merge LeftT and RightT into merged type Either
    #[derive(Clone, Debug)]
    enum Either<T> {
        L(T),
        R(T),
    }
    use Either::*;

    impl<T> PartialEq for Either<EndpointOC<T>>
    where
        T: PartialEq + Clone,
    {
        fn eq(&self, other: &Self) -> bool {
            match self {
                L(a) => match other {
                    L(b) => Left(a.clone()) == Left(b.clone()),
                    R(b) => Left(a.clone()) == Right(b.clone()),
                },
                R(a) => match other {
                    L(b) => Right(a.clone()) == Left(b.clone()),
                    R(b) => Right(a.clone()) == Right(b.clone()),
                },
            }
        }
    }

    impl<T> PartialOrd for Either<EndpointOC<T>>
    where
        T: Ord + Clone,
    {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            match self {
                L(a) => match other {
                    L(b) => Left(a.clone()).partial_cmp(&Left(b.clone())),
                    R(b) => Left(a.clone()).partial_cmp(&Right(b.clone())),
                },
                R(a) => match other {
                    L(b) => Right(a.clone()).partial_cmp(&Left(b.clone())),
                    R(b) => Right(a.clone()).partial_cmp(&Right(b.clone())),
                },
            }
        }
    }

    #[test]
    fn test_enpoint_cmp_and_eq() {
        fn lc(i: i32) -> Either<EndpointOC<i32>> {
            L(Closed(i))
        }
        fn rc(i: i32) -> Either<EndpointOC<i32>> {
            R(Closed(i))
        }
        fn lo(i: i32) -> Either<EndpointOC<i32>> {
            L(Open(i))
        }
        fn ro(i: i32) -> Either<EndpointOC<i32>> {
            R(Open(i))
        }

        // ordered elements
        // elements of same index are equal (for example lc(1) == rc(1) )
        let v = vec![
            vec![ro(1)],
            vec![lc(1), rc(1)],
            vec![lo(1)],
            vec![ro(2)],
            vec![lc(2), rc(2)],
            vec![lo(2)],
        ];

        for (ia, va) in v.clone().iter().enumerate() {
            for a in va.clone().iter() {
                for (ib, vb) in v.clone().iter().enumerate() {
                    for b in vb.clone().iter() {
                        // test for eq
                        println!("{:?} {:?}", a, b);
                        assert_eq!(ia == ib, a == b);
                        assert_eq!(ia == ib, b == a);

                        // test for neq
                        assert_eq!(ia != ib, a != b);
                        assert_eq!(ia != ib, b != a);

                        // test for cmp
                        assert_eq!(ia.partial_cmp(&ib), a.partial_cmp(b));
                        assert_eq!(ib.partial_cmp(&ia), b.partial_cmp(a));
                    }
                }
            }
        }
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
        let mut ia = IntervalsFromArray::new(va.as_slice());
        //let mut ia = IntervalsWrap::new(ia);
        let ib = IntervalsFromArray::new(vb.as_slice());
        let ib = IntervalsWrap::new(ib);

        let iah = ia.head(None);
        // compose two intervals applying union operation
        //let ic = ia & ib;

        //let ich = ic.head(None);
        /* 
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
        */
    }

    #[test]
    fn test_and_vec_ref() {
        /* 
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
        let ia = IntervalsFromIterator::new(va.iter().map(|x| x.ref_val()));
        let ib = IntervalsFromIterator::new(vb.iter().map(|x| x.ref_val()));

        // compose two intervals applying union operation
        let ic = ia & ib;
        // convert into vector of intervals
        let vc = ic.into_iter().collect::<Vec<_>>();

        // check result
        assert_eq!(
            vc,
            vec!(
                oc(2, 3, (&"A1", &"B1")),
                co(4, 6, (&"A2", &"B1")),
                co(6, 7, (&"A2", &"B2")),
                oc(9, 11, (&"A3", &"B2")),
            )
        );
        */
    }
}
