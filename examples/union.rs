//! Union two sets of intervals.
//!
//! `or(A, B)` walks both streams in parallel and emits one segment per
//! distinct sub-region. Each output value is `(Option<A>, Option<B>)` so
//! the caller can tell which input(s) covered that region: `(Some, None)`
//! is A-only, `(None, Some)` is B-only, `(Some, Some)` is overlap. Gaps
//! between covered regions are simply not emitted.
//!
//! Run with: `cargo run --example union`

use odsek::*;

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

    for iv in or(ia, ib).into_iter() {
        println!("{:?}", iv);
    }
}
