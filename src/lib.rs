//! ESO Weave foundations library.
//!
//! This crate carries the project foundations: the Config Store
//! ([`config`]) and the Logging subsystem ([`logging`]), plus a per-platform
//! path seam ([`platform`]) that later input and sampling backends extend. The
//! [`beacon`] module manages the on-disk lifecycle of the embedded PixelBeacon
//! addon.

pub mod app;
mod atomic_file;
pub mod automation;
pub mod beacon;
mod bounded_file;
pub mod catalog;
pub mod catalog_pipeline;
pub mod catalog_update;
pub mod collector;
pub mod config;
pub mod data_addon;
pub mod data_maintenance;
pub mod database_query;
pub mod documentation;
pub mod encounter;
pub mod fishing;
pub mod fragcap;
pub mod game;
mod hash;
pub mod icon_cache;
pub mod input;
pub mod local_service;
pub mod logging;
mod mcp_state;
pub mod pixelbus;
pub mod platform;
pub mod player_state;
pub mod potion;
pub mod recommendation;
mod saved_variables;
pub mod weave;

/// Returns the crate version, single-sourced from `Cargo.toml`.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
