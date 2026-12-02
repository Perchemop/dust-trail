# Progress Update — v2.0.0 (PR #52 merged 2026-12-01)

## v2.0.0 Release + v2.1.0 Feature Removal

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
- Compile proof is CI run `46622418623` (head `c7f1071`), not a local build.
- No `#[allow(dead_code)]` remaining in `gui/`
- No references to deleted items in `release_notes.rs` or `save_dialog.rs`
- `render::camera::Camera` (isometric) untouched — the real render camera
- Toolbar layout preserved: one horizontal row, right-to-left cluster
- Time-of-day label is plain `ui.label()` with glyph + 24-hr clock
- Cargo.lock restored from main

### Merged
- PR #52 squash-merged by the Dev account (`Perchemop`) at `2026-12-01T10:13:05Z`; merge commit `32f1569` on `main`.
- Merge method: squash. Rebase was rejected because the branch carried merge commits, and branch protection disallows merge commits; squash keeps linear history (D-009).
- Green verification: CI run `46622418623` at head `c7f1071` reported `=== CI RESULT: SUCCESS ===`.
- Required checks green: `check`, `Build (windows-x86_64)`, `Build (macos-arm64)`, `Build (linux-arm64)`, `supply-chain`, `pr-author-is-dev`, `personal-data-scan`, `secret-scan`.

### TDD evidence (RED then GREEN)
- C1 `moving_the_player_advances_the_world_clock` (game.rs) — RED before `Game::move_player` called `advance_turn()`; GREEN after the call was added.
- C2 `save_without_time_of_day_still_loads` (save.rs) — RED before `World.time_of_day` carried `#[serde(default)]`; GREEN after the save-migration default landed.
- C3 `sprite_cache_is_keyed_by_the_current_light` (game.rs) — RED while the cache key used a hardcoded light; GREEN after the key used the real time-of-day light.
- Crash-report hang: RED in cancelled run `46401474985`, GREEN in run `46622418623` (root cause was the `scrub_secrets` infinite loop, not audio).

### Next
- Tag and publish `v2.0.0` with installers, `SHA256SUMS.txt`, signature and SBOM.
- Verify the release assets with `gh release view v2.0.0`.
- Open v2.1.0 tickets: per-entity walk-cycle/idle animations, the full 21-kind 5+ primitive content set, signed installers (signtool/codesign/minisign), minisign verification in update-check, and the debug camera.