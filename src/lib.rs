//mod interval;

//! # Library for composing [intervals](https://en.wikipedia.org/wiki/Interval_(mathematics))
//!
//! compose two intervals
//! ```
//! use interval::*;
//!
//! // create first interval [1,3] containing value "A"
//! let ia = Interval::new(Endpoint::Closed(1), Endpoint::Closed(3), "A");
//! // create other interval (2,4) containing value "B"
//! let ib = Interval::new(Endpoint::Open(2), Endpoint::Open(4), "B");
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
//! assert_eq!(and_ab_vec[0], Interval::new(Endpoint::Open(2), Endpoint::Closed(3), ("A","B")));
//! ```

mod interval;
pub use self::interval::*;

mod intervals;
pub use self::intervals::*;

mod or;
pub use self::or::*;

mod and;
pub use self::and::*;
