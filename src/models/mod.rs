//! Data models for GDELT data.
//!
//! This module contains Rust representations of GDELT data structures,
//! including events, GKG records, and mentions.

pub mod cameo;

// These modules contain TSV parsers for future bulk data import
#[allow(dead_code)]
pub mod event;
#[allow(dead_code)]
pub mod gkg;
#[allow(dead_code)]
pub mod mention;

