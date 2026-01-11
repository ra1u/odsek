//! # Library for composing [intervals](https://en.wikipedia.org/wiki/Interval_(mathematics))
//!
//! ## Features
//!
//! * no_std - library is usable in no_std environment (no heap allocation)
//! * Interval is pair of two Positions and Value ((left, right), value)
//!   * Position is any type implementing PartialOrd and Clone and Value is any type implementing Copy
//! * Interval is closed or open on left or right side
//! * Intervals is ordered and non-overlaping set of intervals. It is commonly created from Iterator of Intervals.
//! * Intervals can be composed with union or intersection
//!
//! ## Examples
//!
//! compose two intervals
//! ```
//! use interval::*;
//!
//! // create first interval [1,3] containing value "A"
//! let ia = Interval::new(EndpointOC::Closed(1), EndpointOC::Closed(3), "A");
//! // create other interval (2,4) containing value "B"
//! let ib = Interval::new(EndpointOC::Open(2), EndpointOC::Open(4), "B");
//!
//! // convert single interval into intervals (set of intervals)
//! let isa = IntervalsSingle::new(ia);
//! let isb = IntervalsSingle::new(ib);
//!
//! // compose two intervals applying union operation
//! let and_ab = isa & isb;
//! // convert into vector of intervals
//! let and_ab_vec = and_ab.into_iter().collect::<Vec<_>>();
//!
//! // check result is interval (2,3] containing tuple ("A","B")
//! assert_eq!(and_ab_vec.len(), 1);
//! assert_eq!(and_ab_vec[0], Interval::new(EndpointOC::Open(2), EndpointOC::Closed(3), ("A","B")));
//! ```

// no_std when not testing
#![cfg_attr(not(test), no_std)]

mod interval;
pub use self::interval::*;

mod interval_oc;
pub use self::interval_oc::*;

mod intervals;
pub use self::intervals::*;

mod iterator;
pub use self::iterator::*;

mod or;
pub use self::or::*;

mod and;
pub use self::and::*;

mod util;
pub use self::util::*;

mod interval_single;
pub use self::interval_single::*;

mod map;
pub use self::map::*;


mod intervals_cache;
pub use self::intervals_cache::*;