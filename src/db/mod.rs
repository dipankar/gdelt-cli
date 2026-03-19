//! Database module for local data storage and analytics.
//!
//! This module provides:
//! - DuckDB for analytics queries on GDELT data
//! - SQLite for lightweight caching and metadata

pub mod cache;
pub mod duckdb;

pub use cache::CacheDb;
pub use duckdb::AnalyticsDb;
