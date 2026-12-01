# Progress Update — PR #52, Branch opencode/ci

## v2.0.0 + v2.1.0 Feature Removal

### Completed
- Removed unwired debug-camera/viewport feature from v2.0.0 branch (guide §20 dead-code prohibition)
  - Removed `pub mod camera;` and `pub mod viewport;` from `gui/mod.rs`
  - Removed `viewport: viewport::Viewport` field and `#[allow(dead_code)]` from `struct Gui`
  - Removed `debug_camera` field and `DebugCameraState` struct from `gui/settings.rs`
  - Added time-of-day display to toolbar (`☀ HH:MM` / `☽ HH:MM`)
  - Verified no remaining references to deleted GUI items in codebase (grep clean except `render::camera::Camera` isometric camera)
  - Verified `Settings` does not use `#[serde(deny_unknown_fields)]` — old config files load safely
  - **File deletion:** `gui/camera.rs` and `gui/viewport.rs` deleted by parent session (subagent cannot use shell write)

- Crash-report crate restored from main (v0.3.0) + fixes applied:
  - `scrub_secrets`: infinite loop fixed with advancing search offset; pattern prefix preserved
  - `scrub_path_fragments`: Windows OOB fixed (`i + 2 < chars.len()`)
  - `issue_title`: char-boundary-safe truncation on `report.message` (not backtrace)
  - 6 regression tests added

- Animation scaffolding removed (guide §20 dead-code prohibition):
  - 20 `animations: HashMap::new()` entries removed from `build_model_registry()` in game.rs
  - `animations` field + `animated_primitives()` removed from `ObjectModel` (render/model.rs)
  - `animation_frame` field removed from `CacheKey` (render/cache.rs)
  - `anim_frame` parameter removed from `Rasteriser::render` (render/raster.rs)
  - `pub mod animation;` removed from render/mod.rs
  - `render/animation.rs` deleted
  - Test helpers updated, animation-related tests removed

- Audio latch bug fix (COMPLETED in sound.rs):
  - `record_audio_available`: compare_exchange (Unknown → Available only)
  - `latch_audio_headless`: unconditional store of Headless
  - `cfg!(test)` guard in `SoundManager::new()` for instant stub in tests

### Verified
- GUI edits compile and structure preserved (toolbar layout, right-to-left cluster)
- No `#[allow(dead_code)]` remaining in `gui/`
- No references to deleted items in `release_notes.rs` or `save_dialog.rs`
- `render::camera::Camera` (isometric) untouched — the real render camera
- Toolbar layout preserved: one horizontal row, right-to-left cluster
- Time-of-day label is plain `ui.label()` with glyph + 24-hr clock
- Cargo.lock restored from main

### In Progress
- 3 RED tests in place (expect failures in RED CI cycle):
  - C1: `moving_the_player_advances_the_world_clock` (game.rs) — `advance_turn()` not called
  - C2: `save_without_time_of_day_still_loads` (save.rs) — `World.time_of_day` lacks `#[serde(default)]`
  - C3: `sprite_cache_is_keyed_by_the_current_light` (game.rs) — cache key uses hardcoded light

### Still To Do
- RED CI cycle (ci.sh run — expect 3 test failures for C1/C2/C3)
- GREEN CI cycle (apply 3 production fixes):
  1. Call `self.world.advance_turn()` in `Game::move_player()` (game.rs ~line 1000)
  2. Add `#[serde(default)]` to `World.time_of_day` (world.rs:156) + fix save migration
  3. Fix sprite cache key to use real time-of-day light (game.rs:343)
- CI green
- Merge PR #52 via ci.sh merge
- Update tracking files (CHANGELOG, DECISIONS, PROGRESS, ROADMAP, REQUIREMENTS_TRACEABILITY, docs/tokens.md, docs/gaps.md)
- Tag and publish v2.0.0 with installers
- Verify assets via gh release view