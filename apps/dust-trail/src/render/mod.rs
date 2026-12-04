//! Render module: software 3D primitive rasteriser for ASCII viewport.
//!
//! Pure Rust and headless (no egui/eframe dependency) so model and content-set
//! tests run in the default-feature CI pass (T-301). The egui frontend in
//! `gui/` consumes the `Sprite`s produced here.

pub mod primitive;
pub mod model;
pub mod raster;
pub mod glyph;
pub mod sprite;
pub mod composite;
pub mod cache;
pub mod camera;
pub mod animation;
pub mod debug_camera;

// Re-export key types for convenience
pub use primitive::{Primitive, PrimitiveKind, Transform, Material};
pub use model::{ObjectModel, ModelKey, BoundingBox, ModelRegistry, EntityKind, DrawKey, standard_registry};
pub use raster::Rasteriser;
pub use glyph::luminance_to_glyph;
pub use sprite::Sprite;
pub use composite::composite_sprite;
pub use cache::{SpriteCache, CacheKey, LightState, Orientation};
pub use camera::Camera;
pub use animation::{AnimKey, Animation, AnimFrame, PrimitiveDelta, LoopMode, AnimationController, frame_content_hash};
pub use debug_camera::{DebugCamera, Projector, Projection};