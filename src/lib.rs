//! # Lazy interval-set composition
//!
//! `odsek` provides allocation-free, pull-based composition of ordered,
//! non-overlapping mathematical interval sets. Each [`Interval`] carries a
//! value, so intersections and unions can also be read as joins over tagged
//! segments.
//!
//! The core API is `no_std` and does not allocate. Streams are queried through
//! [`Intervals::head`], which returns the next interval after a requested
//! position; iteration and combinators are layered on top of that primitive.
//!
//! ## Endpoint flavors
//!
//! * [`EndpointOC`] supports explicitly open or closed boundaries.
//! * [`EndpointSymmetric`] represents the common `[a, b)` convention: closed
//!   on the left, open on the right.
//!
//! ## Composition
//!
//! With the default `operators` feature, `&` computes intersection and `|`
//! computes union. Disable default features to use the explicit [`and`] and
//! [`or`] functions instead.
//!
//! ## Examples
//!
//! Build interval sets with [`IntervalsFromArray`] and compose them. Each
//! output segment carries the values from whichever input(s) covered it.
//!
//! ```
//! use odsek::*;
//!
//! fn cc<V>(a: i32, b: i32, v: V) -> Interval<EndpointOC<i32>, V> {
//!     Interval::new(EndpointOC::Closed(a), EndpointOC::Closed(b), v)
//! }
//! fn co<V>(a: i32, b: i32, v: V) -> Interval<EndpointOC<i32>, V> {
//!     Interval::new(EndpointOC::Closed(a), EndpointOC::Open(b), v)
//! }
//! fn oc<V>(a: i32, b: i32, v: V) -> Interval<EndpointOC<i32>, V> {
//!     Interval::new(EndpointOC::Open(a), EndpointOC::Closed(b), v)
//! }
//! fn oo<V>(a: i32, b: i32, v: V) -> Interval<EndpointOC<i32>, V> {
//!     Interval::new(EndpointOC::Open(a), EndpointOC::Open(b), v)
//! }
//!
//! // A = { [1,3] "A1", [4,7) "A2", (9,11] "A3" }
//! let va = [cc(1, 3, "A1"), co(4, 7, "A2"), oc(9, 11, "A3")];
//! // B = { (2,6) "B1", [6,12] "B2", [12,14] "B3" }
//! let vb = [oo(2, 6, "B1"), cc(6, 12, "B2"), cc(12, 14, "B3")];
//!
//! let ia = IntervalsFromArray::new(&va);
//! let ib = IntervalsFromArray::new(&vb);
//!
//! let intersection = and(ia, ib).into_iter().collect::<Vec<_>>();
//! assert_eq!(
//!     intersection,
//!     vec![
//!         oc(2, 3, ("A1", "B1")),
//!         co(4, 6, ("A2", "B1")),
//!         co(6, 7, ("A2", "B2")),
//!         oc(9, 11, ("A3", "B2")),
//!     ],
//! );
//! ```

// no_std when not testing
#![cfg_attr(not(test), no_std)]

mod interval;
pub use self::interval::*;

mod endpointoc;
mod endpointsymmetric;

mod endpoint;
pub use self::endpoint::*;

pub(crate) mod ivs;
pub use self::ivs::*;

mod iterator;
pub use self::iterator::*;
