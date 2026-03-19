//! GDELT API client module.
//!
//! This module provides HTTP clients for all GDELT APIs:
//! - DOC 2.0 API (news articles)
//! - GEO 2.0 API (geographic data)
//! - TV 2.0 API (television news)
//! - TV AI API (AI-enhanced TV analysis)

pub mod client;
pub mod doc;
pub mod geo;
pub mod tv;

