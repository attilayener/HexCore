//! Composition-root boundary.
//!
//! Wiring of concrete adapters to ports belongs here; the adapter crates are
//! introduced by their own architecture issues. Runtime crates may depend
//! inward on `hexcore-ports` and `hexcore-core`, never the reverse.

use hexcore_core as _;
use hexcore_ports as _;
