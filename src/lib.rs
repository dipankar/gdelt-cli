//! GDELT CLI Library
//!
//! This library provides access to the GDELT Project data and APIs.
//! It is primarily used by the `gdelt` CLI binary, but can also be
//! used as a library for programmatic access.

pub mod analytics;
pub mod api;
pub mod cli;
pub mod config;
pub mod daemon;
pub mod data;
pub mod db;
pub mod enrich;
pub mod error;
pub mod mcp;
pub mod models;
pub mod skill;
