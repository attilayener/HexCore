#![forbid(unsafe_code)]

//! Driving and driven seam boundary.
//!
//! Port trait signatures are specified by issues #9, #15, and #16. The only
//! permitted workspace dependency is `hexcore-core`.

// Makes the inward edge explicit until the trait definitions from #9 land.
use hexcore_core as _;
