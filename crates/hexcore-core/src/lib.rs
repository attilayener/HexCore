#![forbid(unsafe_code)]

//! Pure Sans-I/O kernel boundary.
//!
//! This crate owns no clock, filesystem, socket, process, environment,
//! randomness, or async-runtime access. The domain model and nine-phase step
//! machine are specified by issues #6 and #7; no domain types are introduced
//! here so this scaffold cannot diverge from that specification.

// Keeps the crate compiling as an empty boundary until #6 lands.
