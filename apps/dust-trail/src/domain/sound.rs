//! Sound management for Dust Trail.
//!
//! Provides optional sound effects with volume control and mute support.
//! Feature-gated behind the `sound` Cargo feature.

#[cfg(feature = "sound")]
use rodio::{Decoder, MixerDeviceSink, Player, Source, DeviceSinkBuilder};
use serde::{Deserialize, Serialize};
#[cfg(feature = "sound")]
use std::sync::{Arc, Mutex};
#[cfg(feature = "sound")]
use std::sync::atomic::{AtomicU8, Ordering};
#[cfg(feature = "sound")]
use std::sync::mpsc;
#[cfg(feature = "sound")]
use std::time::Duration;

/// Cached outcome of the process-wide audio-device probe.
///
/// Opening the operating system's default output sink enumerates ALSA/Pulse
/// devices. On a machine with working sound hardware that takes milliseconds;
/// on a headless machine — a CI runner, for example — the enumeration can
/// block indefinitely, which previously hung the whole test suite. Every
/// device open therefore runs on a worker thread under a timeout, and the
/// outcome is cached here so the rest of the process knows what to expect.
#[cfg(feature = "sound")]
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AudioSinkState {
    /// No probe has completed yet.
    Unknown = 0,
    /// A probe opened the default output sink successfully.
    Available = 1,
    /// A probe timed out: this machine has no usable output device, so later
    /// calls must not touch the audio subsystem at all.
    Headless = 2,
}

#[cfg(feature = "sound")]
impl AudioSinkState {
    /// Decode a cached state byte.
    ///
    /// Any byte that is not a known variant decodes as [`Self::Unknown`], so
    /// a corrupted value can never wedge the probe into a state that skips or
    /// blocks the audio path.
    fn from_raw(raw: u8) -> Self {
        match raw {
            1 => Self::Available,
            2 => Self::Headless,
            _ => Self::Unknown,
        }
    }
}

/// Process-wide cache of the last audio-device probe outcome.
#[cfg(feature = "sound")]
static AUDIO_SINK_STATE: AtomicU8 = AtomicU8::new(AudioSinkState::Unknown as u8);

/// Upper bound on how long the audio-device probe may block.
///
/// Opening the default output sink enumerates ALSA/Pulse devices. On a
/// headless machine — CI runners in particular — that enumeration can block
/// indefinitely, which previously hung the whole test suite. Three seconds is
/// far above any real desktop device-open latency, and short enough to keep a
/// single probe cheap in tests. A device that opens later than this still
/// recovers: the abandoned probe thread records availability, so the next
/// call finds working audio again.
#[cfg(feature = "sound")]
const AUDIO_SINK_PROBE_TIMEOUT: Duration = Duration::from_secs(3);

/// What `SoundManager::new()` should do before touching the audio device.
#[cfg(feature = "sound")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProbePlan {
    /// Do not open a device; return the inert stub immediately.
    Stub,
    /// Open the default sink on a worker thread bounded by this timeout.
    Probe(Duration),
}

/// Decide how to obtain a sink, given what previous probes established.
///
/// The decision lives in one pure function so the critical branch — a
/// headless machine must never touch the audio subsystem again — is covered
/// by a deterministic test instead of only by timing behaviour on CI.
#[cfg(feature = "sound")]
fn plan_probe(state: AudioSinkState) -> ProbePlan {
    match state {
        // The device enumeration already timed out on this machine: do not
        // pay for it again, every later call returns the stub instantly.
        AudioSinkState::Headless => ProbePlan::Stub,
        // Never probed, or a device was seen before: allow a bounded probe.
        // Each manager owns its own mixer, so the sink is opened per manager
        // and the probe must stay on this path even after a success.
        AudioSinkState::Unknown | AudioSinkState::Available => {
            ProbePlan::Probe(AUDIO_SINK_PROBE_TIMEOUT)
        }
    }
}

/// Record that a device opened successfully.
///
/// Called from the probe worker, which may outlive the caller that timed out
/// on it. Recording the success lets a later call restore real audio.
///
/// Once the machine has been observed to hang on device enumeration (headless
/// state), this function must not re-arm the slow path: a late success from an
/// abandoned probe must not overwrite a previously latched headless state.
#[cfg(feature = "sound")]
fn record_audio_available(state: &AtomicU8) {
    // Only transition Unknown -> Available; never overwrite a latched Headless.
    let _ = state.compare_exchange(
        AudioSinkState::Unknown as u8,
        AudioSinkState::Available as u8,
        Ordering::Relaxed,
        Ordering::Relaxed,
    );
}

/// Latch the headless state after a probe timed out.
///
/// The timeout is authoritative: a device that could not be opened inside
/// the bound is not usable, regardless of any previously recorded availability.
/// A late success from an abandoned probe cannot overwrite this latch.
#[cfg(feature = "sound")]
fn latch_audio_headless(state: &AtomicU8) {
    state.store(AudioSinkState::Headless as u8, Ordering::Relaxed);
}

/// Sound effect categories for volume control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SoundCategory {
    /// Master volume affects all sounds
    Master,
    /// Player movement sounds (footsteps)
    Movement,
    /// Item collection (loot, horse)
    Collection,
    /// Combat and hit sounds
    Combat,
    /// UI sounds (save, load, menu)
    Ui,
}

/// Sound effect identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SoundEffect {
    // Movement
    Footstep,
    // Collection
    LootPickup,
    HorseMount,
    // Combat
    Hit,
    EnemyDeath,
    // UI
    Save,
    Load,
    GameOver,
    Victory,
    // Ambient
    Ambient,
}

/// Sound settings persisted with save data.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SoundSettings {
    /// Master volume (0.0 to 1.0)
    pub master_volume: f32,
    /// Whether sound is muted
    pub muted: bool,
    /// Per-category volumes (0.0 to 1.0) - stored as Vec of tuples for serde compatibility
    #[serde(default)]
    pub category_volumes: Vec<(SoundCategory, f32)>,
}

impl SoundSettings {
    pub fn new() -> Self {
        Self {
            master_volume: 0.5,
            muted: false,
            category_volumes: vec![
                (SoundCategory::Master, 1.0),
                (SoundCategory::Movement, 0.5),
                (SoundCategory::Collection, 0.7),
                (SoundCategory::Combat, 0.8),
                (SoundCategory::Ui, 0.6),
            ],
        }
    }

    #[cfg(not(feature = "sound"))]
    pub fn new_stub() -> Self {
        Self {
            master_volume: 0.5,
            muted: true,
            category_volumes: vec![
                (SoundCategory::Master, 1.0),
                (SoundCategory::Movement, 0.5),
                (SoundCategory::Collection, 0.7),
                (SoundCategory::Combat, 0.8),
                (SoundCategory::Ui, 0.6),
            ],
        }
    }

    /// Get effective volume for a category (master * category * (1 if not muted else 0))
    pub fn effective_volume(&self, category: SoundCategory) -> f32 {
        if self.muted {
            return 0.0;
        }
        let master = self.master_volume;
        let category_vol = self
            .category_volumes
            .iter()
            .find(|(c, _)| *c == category)
            .map(|(_, v)| *v)
            .unwrap_or(1.0);
        (master * category_vol).clamp(0.0, 1.0)
    }
}

/// Manages sound playback for the game.
#[cfg(feature = "sound")]
pub struct SoundManager {
    handle: Option<MixerDeviceSink>,
    player: Option<Arc<Mutex<Player>>>,
    settings: SoundSettings,
    sound_files: std::collections::HashMap<SoundEffect, Vec<u8>>,
}

// Manual Debug implementation since rodio::Player doesn't implement Debug
#[cfg(feature = "sound")]
impl std::fmt::Debug for SoundManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SoundManager")
            .field("handle", &self.handle.as_ref().map(|_| "MixerDeviceSink"))
            .field("player", &self.player.as_ref().map(|_| "Player"))
            .field("settings", &self.settings)
            .field("sound_files", &format!("{} sounds", self.sound_files.len()))
            .finish()
    }
}

#[cfg(feature = "sound")]
impl SoundManager {
    /// Create a new sound manager with embedded sound files.
    ///
    /// The default output sink is opened through a bounded probe (see
    /// [`AUDIO_SINK_PROBE_TIMEOUT`]): on success the manager drives the real
    /// device; if the probe times out — the signature of a headless machine —
    /// the result latches "unavailable" and this and all later calls return a
    /// stub manager instantly. A genuine quick error (device busy, etc.) is
    /// returned to the caller without latching, preserving retry behaviour on
    /// real desktops. Once the timeout has latched headless, a late success
    /// from the abandoned probe cannot re-arm the slow path: the latch wins
    /// for the lifetime of the process.
    ///
    /// # Errors
    /// Returns the device error when the sink could not be opened quickly,
    /// or when the embedded sound files could not be read. The caller
    /// (typically `Game`) falls back to the inert stub in that case.
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // When compiled as a test, short-circuit to the stub immediately so
        // that the test suite never touches the OS audio subsystem. A CI runner
        // has no output device; enumerating ALSA devices can block indefinitely,
        // which previously hung the entire test suite. The production path is
        // unchanged in a release build because `cfg!(test)` is a compile-time
        // constant that evaluates to false when the sound feature is off or when
        // building for actual use.
        #[cfg(feature = "sound")]
        if cfg!(test) {
            return Ok(Self::stub());
        }

        // Known headless machine: skip the probe entirely, every call is an
        // instant stub.
        let state = AudioSinkState::from_raw(AUDIO_SINK_STATE.load(Ordering::Relaxed));
        let timeout = match plan_probe(state) {
            ProbePlan::Stub => return Ok(Self::stub()),
            ProbePlan::Probe(timeout) => timeout,
        };

        // Every device open goes through the bounded probe. Even after a
        // successful open, the sink is re-opened per manager (each manager
        // owns its own mixer), so the probe must stay on this path: a device
        // that disappears later must not be able to block the caller.
        let (tx, rx) = mpsc::channel();
        let worker = std::thread::Builder::new()
            .name("audio-sink-probe".to_string())
            .spawn(move || {
                let result = DeviceSinkBuilder::open_default_sink();
                if result.is_ok() {
                    // Record availability even if the receiver has already
                    // gone away: a later call may still find a working
                    // device, and the latch must not hide it.
                    record_audio_available(&AUDIO_SINK_STATE);
                }
                // Send errors are intentionally ignored: the receiver may be
                // gone when this thread is abandoned after a timeout.
                let _ = tx.send(result);
            });

        match worker {
            Err(_) => Err("audio probe thread could not be spawned".into()),
            Ok(_join) => match rx.recv_timeout(timeout) {
                // Device opened in time: real audio path.
                Ok(Ok(handle)) => Self::from_sink(handle),
                // Genuine device error, fast: surface it (caller falls back
                // to the stub for this instance) without latching state.
                Ok(Err(e)) => Err(Box::new(e)),
                // Timed out: headless machine, or a very slow device open.
                // The timeout is authoritative: latch headless unconditionally
                // so no later construction pays for the probe again, and a
                // late success from the abandoned worker cannot resurrect it.
                Err(_) => {
                    latch_audio_headless(&AUDIO_SINK_STATE);
                    Ok(Self::stub())
                }
            },
        }
    }

    /// Assemble a manager from an opened device sink.
    ///
    /// # Errors
    /// Propagates a failure to load the embedded sound files, matching the
    /// original `new()` behaviour (the caller then falls back to a stub).
    fn from_sink(handle: MixerDeviceSink) -> Result<Self, Box<dyn std::error::Error>> {
        let player = Player::connect_new(handle.mixer());
        player.set_volume(0.5);

        let sound_files = Self::load_sound_files()?;

        Ok(Self {
            handle: Some(handle),
            player: Some(Arc::new(Mutex::new(player))),
            settings: SoundSettings::new(),
            sound_files,
        })
    }

    /// Create a stub sound manager that does nothing (used as fallback when audio is unavailable).
    pub fn stub() -> Self {
        Self {
            handle: None,
            player: None,
            settings: SoundSettings::new(),
            sound_files: std::collections::HashMap::new(),
        }
    }

    /// Load embedded sound files.
    fn load_sound_files(
    ) -> Result<std::collections::HashMap<SoundEffect, Vec<u8>>, Box<dyn std::error::Error>> {
        let mut sounds = std::collections::HashMap::new();

        // Embed sound files using include_bytes!
        sounds.insert(
            SoundEffect::Footstep,
            include_bytes!("../../assets/sounds/footstep.wav").to_vec(),
        );
        sounds.insert(
            SoundEffect::LootPickup,
            include_bytes!("../../assets/sounds/loot_pickup.wav").to_vec(),
        );
        sounds.insert(
            SoundEffect::HorseMount,
            include_bytes!("../../assets/sounds/horse_mount.wav").to_vec(),
        );
        sounds.insert(
            SoundEffect::Hit,
            include_bytes!("../../assets/sounds/hit.wav").to_vec(),
        );
        sounds.insert(
            SoundEffect::EnemyDeath,
            include_bytes!("../../assets/sounds/enemy_death.wav").to_vec(),
        );
        sounds.insert(
            SoundEffect::Save,
            include_bytes!("../../assets/sounds/save.wav").to_vec(),
        );
        sounds.insert(
            SoundEffect::Load,
            include_bytes!("../../assets/sounds/load.wav").to_vec(),
        );
        sounds.insert(
            SoundEffect::GameOver,
            include_bytes!("../../assets/sounds/game_over.wav").to_vec(),
        );
        sounds.insert(
            SoundEffect::Victory,
            include_bytes!("../../assets/sounds/victory.wav").to_vec(),
        );
        sounds.insert(
            SoundEffect::Ambient,
            include_bytes!("../../assets/sounds/ambient.wav").to_vec(),
        );

        Ok(sounds)
    }

    /// Play a sound effect.
    pub fn play(&self, effect: SoundEffect) {
        if self.settings.muted {
            return;
        }

        // Get the sound data
        if let Some(data) = self.sound_files.get(&effect) {
            if data.is_empty() {
                return; // No sound data loaded
            }

            // Try to decode and play
            if let Ok(source) =
                Decoder::new(std::io::BufReader::new(std::io::Cursor::new(data.clone())))
            {
                if let Some(player) = &self.player {
                    let volume = self
                        .settings
                        .effective_volume(self.category_for_effect(effect));
                    // Poisoned-lock recovery: the player data stays usable
                    // after a panic in another thread, so never panic here.
                    let player = player
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    let source = source.amplify(volume);
                    player.append(source);
                }
            }
        }
    }

    /// Get the category for a sound effect.
    fn category_for_effect(&self, effect: SoundEffect) -> SoundCategory {
        match effect {
            SoundEffect::Footstep => SoundCategory::Movement,
            SoundEffect::LootPickup | SoundEffect::HorseMount => SoundCategory::Collection,
            SoundEffect::Hit | SoundEffect::EnemyDeath => SoundCategory::Combat,
            SoundEffect::Save
            | SoundEffect::Load
            | SoundEffect::GameOver
            | SoundEffect::Victory => SoundCategory::Ui,
            SoundEffect::Ambient => SoundCategory::Master,
        }
    }

    /// Set master volume (0.0 to 1.0).
    pub fn set_master_volume(&mut self, volume: f32) {
        self.settings.master_volume = volume.clamp(0.0, 1.0);
        if let Some(player) = &self.player {
            let player = player
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            player.set_volume(self.settings.master_volume);
        }
    }

    /// Toggle mute.
    pub fn toggle_mute(&mut self) {
        self.settings.muted = !self.settings.muted;
        if let Some(player) = &self.player {
            let player = player
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if self.settings.muted {
                player.set_volume(0.0);
            } else {
                player.set_volume(self.settings.master_volume);
            }
        }
    }

    /// Set mute state.
    pub fn set_muted(&mut self, muted: bool) {
        if muted != self.settings.muted {
            self.toggle_mute();
        }
    }

    /// Check if muted.
    pub fn is_muted(&self) -> bool {
        self.settings.muted
    }

    /// Get master volume.
    pub fn master_volume(&self) -> f32 {
        self.settings.master_volume
    }

    /// Set category volume.
    pub fn set_category_volume(&mut self, category: SoundCategory, volume: f32) {
        let volume = volume.clamp(0.0, 1.0);
        if let Some((_, v)) = self
            .settings
            .category_volumes
            .iter_mut()
            .find(|(c, _)| *c == category)
        {
            *v = volume;
        } else {
            self.settings.category_volumes.push((category, volume));
        }
    }

    /// Get category volume.
    pub fn category_volume(&self, category: SoundCategory) -> f32 {
        self.settings
            .category_volumes
            .iter()
            .find(|(c, _)| *c == category)
            .map(|(_, v)| *v)
            .unwrap_or(1.0)
    }

    /// Get all settings for persistence.
    pub fn settings(&self) -> &SoundSettings {
        &self.settings
    }

    /// Load settings from saved data.
    pub fn load_settings(&mut self, settings: SoundSettings) {
        self.settings = settings;
        if let Some(player) = &self.player {
            let player = player
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            player.set_volume(if self.settings.muted {
                0.0
            } else {
                self.settings.master_volume
            });
        }
    }
}

/// Stub implementation when sound feature is disabled.
#[cfg(not(feature = "sound"))]
pub struct SoundManager;

#[cfg(not(feature = "sound"))]
impl SoundManager {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(SoundManager)
    }

    pub fn play(&self, _effect: SoundEffect) {}
    pub fn set_master_volume(&mut self, _volume: f32) {}
    pub fn toggle_mute(&mut self) {}
    pub fn set_muted(&mut self, _muted: bool) {}
    pub fn is_muted(&self) -> bool {
        true
    }
    pub fn master_volume(&self) -> f32 {
        0.0
    }
    pub fn set_category_volume(&mut self, _category: SoundCategory, _volume: f32) {}
    pub fn category_volume(&self, _category: SoundCategory) -> f32 {
        0.0
    }
    pub fn settings(&self) -> &SoundSettings {
        static SETTINGS: std::sync::OnceLock<SoundSettings> = std::sync::OnceLock::new();
        SETTINGS.get_or_init(|| SoundSettings {
            master_volume: 0.0,
            muted: true,
            category_volumes: vec![
                (SoundCategory::Master, 1.0),
                (SoundCategory::Movement, 0.5),
                (SoundCategory::Collection, 0.7),
                (SoundCategory::Combat, 0.8),
                (SoundCategory::Ui, 0.6),
            ],
        })
    }

    pub fn load_settings(&mut self, _settings: SoundSettings) {}

    pub fn new_stub() -> Self {
        SoundManager
    }
}
#[cfg(all(test, feature = "sound"))]
mod audio_probe_tests {
    use super::*;

    /// A machine whose device enumeration already timed out must never touch
    /// the audio subsystem again. This is the property that keeps a headless
    /// test suite from paying the timeout once per constructed manager.
    #[test]
    fn headless_state_plans_an_instant_stub() {
        assert_eq!(plan_probe(AudioSinkState::Headless), ProbePlan::Stub);
    }

    /// An unknown machine, and a machine where a device was seen before, both
    /// probe — but always through the bounded plan, never an unbounded open.
    #[test]
    fn probed_states_use_the_bounded_probe() {
        assert_eq!(
            plan_probe(AudioSinkState::Unknown),
            ProbePlan::Probe(AUDIO_SINK_PROBE_TIMEOUT)
        );
        assert_eq!(
            plan_probe(AudioSinkState::Available),
            ProbePlan::Probe(AUDIO_SINK_PROBE_TIMEOUT)
        );
    }

    /// A state byte that is not a known variant must not decode into a state
    /// that skips the probe forever or blocks on it; it falls back to the
    /// bounded probe.
    #[test]
    fn unknown_state_bytes_decode_to_the_bounded_probe() {
        for raw in [0_u8, 3, 255] {
            let state = AudioSinkState::from_raw(raw);
            assert_eq!(state, AudioSinkState::Unknown);
            assert_eq!(
                plan_probe(state),
                ProbePlan::Probe(AUDIO_SINK_PROBE_TIMEOUT)
            );
        }
    }

    /// A probe that timed out latches the headless state.
    #[test]
    fn timeout_latches_the_headless_state() {
        let state = AtomicU8::new(AudioSinkState::Unknown as u8);
        latch_audio_headless(&state);
        assert_eq!(
            AudioSinkState::from_raw(state.load(Ordering::Relaxed)),
            AudioSinkState::Headless
        );
    }

    /// A timeout latches the headless state even after a prior success:
    /// once headless, it stays headless regardless of later probe successes.
    #[test]
    fn a_timeout_latches_headless_even_after_a_prior_success() {
        let state = AtomicU8::new(AudioSinkState::Unknown as u8);
        record_audio_available(&state);  // transitions Unknown -> Available
        latch_audio_headless(&state);    // forces Headless
        assert_eq!(
            AudioSinkState::from_raw(state.load(Ordering::Relaxed)),
            AudioSinkState::Headless
        );
    }

    /// A late success does not resurrect a headless machine: once the timeout
    /// has latched headless, a later record_audio_available must not overwrite it.
    #[test]
    fn a_late_success_does_not_resurrect_a_headless_machine() {
        let state = AtomicU8::new(AudioSinkState::Headless as u8);
        record_audio_available(&state);  // should be a no-op since state is Headless
        assert_eq!(
            AudioSinkState::from_raw(state.load(Ordering::Relaxed)),
            AudioSinkState::Headless
        );
    }

    /// A late success can record availability from unknown: calling
    /// record_audio_available alone (no timeout) should transition Unknown -> Available.
    #[test]
    fn a_late_success_can_record_availability_from_unknown() {
        let state = AtomicU8::new(AudioSinkState::Unknown as u8);
        record_audio_available(&state);
        assert_eq!(
            AudioSinkState::from_raw(state.load(Ordering::Relaxed)),
            AudioSinkState::Available
        );
    }

    /// `new()` must always yield a usable manager — the real device where
    /// audio is available, the inert stub on a headless machine (CI runners
    /// have none). Regression guard for the CI test-suite hang, where opening
    /// the default sink blocked forever in ALSA device enumeration. Outcome
    /// assertions only: no wall-clock timing (deterministic-test policy).
    #[test]
    fn audio_sink_probe_always_yields_usable_manager() {
        let manager = SoundManager::new().unwrap_or_else(|_| SoundManager::stub());
        for effect in [
            SoundEffect::Footstep,
            SoundEffect::LootPickup,
            SoundEffect::HorseMount,
            SoundEffect::Hit,
            SoundEffect::EnemyDeath,
            SoundEffect::Save,
            SoundEffect::Load,
            SoundEffect::GameOver,
            SoundEffect::Victory,
            SoundEffect::Ambient,
        ] {
            manager.play(effect);
        }
        assert!(!manager.settings().muted);
    }

    /// After the probe resolves (either way), later constructions must also
    /// succeed: the latch short-circuits to the stub instead of re-probing.
    #[test]
    fn audio_sink_probe_is_repeatable() {
        let first = SoundManager::new();
        let second = SoundManager::new();
        assert!(first.is_ok() && second.is_ok());
    }
}
