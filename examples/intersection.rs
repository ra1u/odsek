//! Intersect two sets of intervals.
//!
//! `IntervalsFromArray` lifts a sorted slice of `Interval`s into an
//! `Intervals` stream. Two such streams compose with `and(...)` to yield a
//! third stream whose values are pairs `(A, B)` from the overlapping
//! segments.
//!
//! Run with: `cargo run --example intersection`

use odsek::*;

// helpers for readability: cc=[a,b], co=[a,b), oc=(a,b], oo=(a,b)
fn cc<V>(a: i32, b: i32, v: V) -> Interval<EndpointOC<i32>, V> {
    Interval::new(EndpointOC::Closed(a), EndpointOC::Closed(b), v)
}
fn co<V>(a: i32, b: i32, v: V) -> Interval<EndpointOC<i32>, V> {
    Interval::new(EndpointOC::Closed(a), EndpointOC::Open(b), v)
}
fn oc<V>(a: i32, b: i32, v: V) -> Interval<EndpointOC<i32>, V> {
    Interval::new(EndpointOC::Open(a), EndpointOC::Closed(b), v)
}
fn oo<V>(a: i32, b: i32, v: V) -> Interval<EndpointOC<i32>, V> {
    Interval::new(EndpointOC::Open(a), EndpointOC::Open(b), v)
}

fn main() {
    // A = { [1,3] "A1",  [4,7) "A2",  (9,11] "A3" }
    let va = [cc(1, 3, "A1"), co(4, 7, "A2"), oc(9, 11, "A3")];
    // B = { (2,6) "B1",  [6,12] "B2", [12,14] "B3" }
    let vb = [oo(2, 6, "B1"), cc(6, 12, "B2"), cc(12, 14, "B3")];

    let ia = IntervalsFromArray::new(&va);
    let ib = IntervalsFromArray::new(&vb);

    let result = and(ia, ib).into_iter().collect::<Vec<_>>();

    for iv in &result {
        println!("{:?}", iv);
    }

    assert_eq!(
        result,
        vec![
            oc(2, 3, ("A1", "B1")),
            co(4, 6, ("A2", "B1")),
            co(6, 7, ("A2", "B2")),
            oc(9, 11, ("A3", "B2")),
        ]
    );
}
