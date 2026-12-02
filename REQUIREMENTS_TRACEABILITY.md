# Requirements Traceability

Each requirement ID is traced to an implementation and a CI-verified test.

| ID | Requirement | Source | Status | Implementation | Evidence |
|----|-------------|--------|--------|----------------|----------|
| RT-02 | App runs as a GUI desktop window | User request | Done | `src/gui/mod.rs` (feature `gui`) | CI `cargo test --features gui`, `cargo build --release --features gui` |
| RT-03 | ASCII art rendering of a Western world | User request | Done | `src/domain/frame.rs`, `src/domain/tile.rs` | domain unit tests |
| RT-04 | Turn-based player movement | User request | Done | `src/domain/game.rs::move_player` | `tests: player_can_move_on_ground` |
| RT-05 | Blocked movement into walls / NPCs | guide II.24.1 (edge cases) | Done | `src/domain/game.rs` | `tests: player_cannot_move_into_wall` |
| RT-06 | Collect loot and horse items | User request | Done | `src/domain/game.rs::collect_item` | `tests: collecting_loot_raises_score` |
| RT-07 | Interact with NPCs (sheriff/outlaw) | User request | Done | `src/domain/game.rs::interact` | `tests: interacting_with_sheriff_yields_line` |
| RT-08 | Save and load game state | User request | Done | `src/domain/save.rs`, `src/domain/game.rs` | `tests: save_and_load_roundtrip` |
| RT-09 | Crash-report panic hook parks a scrubbed report | guide §7.1 | Done | `crates/crash-report/src/lib.rs`, `main.rs` | unit tests in crash-report |
| RT-10 | Quiet, fail-soft update-check stub | guide §7.2 | Done | `crates/update-check/src/lib.rs`, `main.rs` | `tests: status_defaults_to_idle` |
| RT-11 | Original product name, no trademarks | guide Part I §2.2 | Done | `DECISIONS.md` (Dust Trail) | N/A (decision record) |
| RT-12 | CI green: fmt, clippy, tests, builds | guide §4 | Done | `.github/workflows/ci.yml` | CI run `44965810348` (commit `fec2013`) — all five required checks green |
| RT-13 | Dual licence MIT OR Apache-2.0 | guide Part I §2.2 | Done | `LICENSE`, `ATTRIBUTION.md` | N/A |
| RT-14 | Headless domain tests (no display) | guide AGENTS.md | Done | `src/domain/*` tests | CI `cargo test --all --locked` |
| RT-15 | GUI-only 3D ASCII rendering (TUI removed) | User request (v2.0.0) | Done | `src/render/rasteriser.rs`, `src/gui/` | CI run `46622418623` (PR #52) |
| RT-16 | Turn-based day/night cycle drives movement | User request (v2.0.0) | Done | `src/domain/game.rs::move_player`, `src/domain/world.rs` | `moving_the_player_advances_the_world_clock` (RED then GREEN, run `46622418623`) |
| RT-17 | Older saves without a time-of-day field still load | guide II.24.1 (compatibility) | Done | `src/domain/save.rs`, `World.time_of_day` `#[serde(default)]` | `save_without_time_of_day_still_loads` (RED then GREEN, run `46622418623`) |
| RT-18 | Sprite cache keyed by current light (no stale shading) | User request (v2.0.0) | Done | `src/domain/game.rs` sprite cache key | `sprite_cache_is_keyed_by_the_current_light` (RED then GREEN, run `46622418623`) |
| RT-19 | Crash-report scrubber terminates and scrubs paths | guide §7.1, II.29.2 | Done | `crates/crash-report/src/lib.rs` (`scrub_secrets`, D-004 path scrub) | 30 crash-report tests; RED hang in run `46401474985`, GREEN in run `46622418623` |

## v2.0.0 verification summary

- PR #52 squash-merged by the Dev account at `2026-12-01T10:13:05Z`; merge commit `32f1569`.
- CI run `46622418623` at head `c7f1071` reported `=== CI RESULT: SUCCESS ===`.
- Required checks green: `check`, `Build (windows-x86_64)`, `Build (macos-arm64)`, `Build (linux-arm64)`, `supply-chain`, `pr-author-is-dev`, `personal-data-scan`, `secret-scan`.

## ID-scheme note

The `RT-*` IDs above are the only requirement identifiers in this file. `ROADMAP.md`
and `PROGRESS.md` reference `T-*` ticket IDs (for example `T-014`, `T-015`,
`T-020`) that have no row here. The two schemes are not yet mapped; the `T-*`
IDs correspond to tickets in the release notes and progress log, and the `RT-*`
IDs correspond to requirements. A future pass should add the mapping rather than
invent one now.
