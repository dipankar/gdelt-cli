//! Command handlers for the GDELT CLI.

pub mod analytics;
pub mod config;
pub mod daemon;
pub mod data;
pub mod db;
pub mod doc;
pub mod enrich;
pub mod events;
pub mod geo;
pub mod gkg;
pub mod schema;
pub mod serve;
pub mod skill;
pub mod tv;

pub use analytics::handle_analytics;
pub use config::handle_config;
pub use daemon::handle_daemon;
pub use data::handle_data;
pub use db::handle_db;
pub use doc::handle_doc;
pub use enrich::handle_enrich;
pub use events::handle_events;
pub use geo::handle_geo;
pub use gkg::handle_gkg;
pub use schema::handle_schema;
pub use serve::handle_serve;
pub use skill::handle_skill;
pub use tv::{handle_tv, handle_tvai};
