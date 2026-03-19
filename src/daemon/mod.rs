//! Daemon module for background GDELT data synchronization.
//!
//! Provides a background process that can automatically sync GDELT data
//! at regular intervals (GDELT updates every 15 minutes).

pub mod process;
pub mod scheduler;
pub mod state;
pub mod sync;

