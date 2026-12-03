//! Dust Trail — original Western-themed ASCII adventure game.
//!
//! Domain-first: `domain` is pure Rust, headless and testable. `gui` is the
//! frontend that renders the `Frame` produced by the domain.
//!
//! Clean-room: original mechanics, art style, and assets.

pub mod domain;

#[cfg(feature = "gui")]
pub mod gui;

/// Render layer: primitives, models, rasteriser, sprite cache. Pure Rust and
/// headless — no egui/eframe dependency — so model/content tests run in the
/// default-feature CI pass (T-301).
pub mod render;

#[cfg(feature = "gui")]
pub mod theme;

pub use domain::{Game, TileType, World};

#[cfg(feature = "gui")]
pub use theme::{Role, Theme, Variant};
