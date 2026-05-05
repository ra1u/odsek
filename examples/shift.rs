//! Translate a set of intervals by a constant offset, then compose.
//!
//! `IntervalShift::new(stream, k)` lazily adds `k` to every endpoint of
//! `stream`. Combinators stack, so we can shift one interval set and
//! intersect the result with another set without materializing any
//! intermediate `Vec`.
//!
//! Run with: `cargo run --example shift`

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

fn main() {
    // A = { [1,3] "A1", [4,7) "A2", (9,11] "A3" }
    let va = [cc(1, 3, "A1"), co(4, 7, "A2"), oc(9, 11, "A3")];

    // 1. Shift A by +5: { [6,8] "A1", [9,12) "A2", (14,16] "A3" }
    println!("-- A shifted by +5 --");
    let ia = IntervalsFromArray::new(&va);
    for iv in IntervalShift::new(ia, 5).into_iter() {
        println!("{:?}", iv);
    }

    // 2. Compose: (A shifted by +5) intersected with B.
    //    B covers [10, 20].
    println!("-- (A + 5) & [10, 20] --");
    let ia = IntervalsFromArray::new(&va);
    let shifted = IntervalShift::new(ia, 5);
    let vb = [cc(10, 20, "B")];
    let ib = IntervalsFromArray::new(&vb);
    for iv in and(shifted, ib).into_iter() {
        println!("{:?}", iv);
    }
}
