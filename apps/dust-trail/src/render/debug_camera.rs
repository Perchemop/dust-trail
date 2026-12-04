//! Debug camera: free orbit/zoom/projection inspection of the world (v2.1.0).
//!
//! Additive to the fixed isometric [`Camera`]: when disabled (the default)
//! gameplay rendering is byte-identical to the normal path. The debug camera
//! is headless and deterministic — all state is plain numbers, all transitions
//! are clamped and saturating, and no method panics on any input.

/// Projection mode of the debug camera.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    /// Classic isometric (the normal gameplay view).
    Isometric,
    /// Perspective foreshortening (closer rows larger).
    Perspective,
}

/// Free debug camera state. Toggled with Ctrl+Shift+C in the GUI.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebugCamera {
    /// Whether the debug camera is active. `false` = normal gameplay camera.
    pub enabled: bool,
    /// Orbit angle around the world centre, degrees. Wraps at 0..360.
    pub yaw_deg: f32,
    /// Elevation angle, degrees. Clamped to 10..=80.
    pub pitch_deg: f32,
    /// Zoom multiplier. Clamped to 0.5..=10.0.
    pub distance: f32,
    /// Projection mode (isometric or perspective).
    pub projection: Projection,
}

impl DebugCamera {
    /// Default state: disabled, matching the classic isometric viewpoint.
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            yaw_deg: 45.0,       // classic isometric yaw
            pitch_deg: 35.264,   // classic isometric pitch
            distance: 1.0,       // 1x zoom
            projection: Projection::Isometric,
        }
    }

    /// Enable/disable the debug camera.
    pub fn toggle(&mut self) {
        // RED-phase stub: implemented in the green step.
    }

    /// Orbit: `dx` rotates yaw, `dy` adjusts pitch (clamped 10..=80).
    pub fn orbit(&mut self, _dx: f32, _dy: f32) {
        // RED-phase stub: implemented in the green step.
    }

    /// Zoom by a multiplicative factor (clamped 0.5..=10.0).
    pub fn zoom(&mut self, _factor: f32) {
        // RED-phase stub: implemented in the green step.
    }

    /// Switch between isometric and perspective projection.
    pub fn toggle_projection(&mut self) {
        // RED-phase stub: implemented in the green step.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_camera_defaults_to_disabled() {
        let cam = DebugCamera::disabled();
        assert!(!cam.enabled);
        assert_eq!(cam.projection, Projection::Isometric);
        assert!((cam.distance - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn toggle_flips_enabled_state() {
        let mut cam = DebugCamera::disabled();
        assert!(!cam.enabled);
        cam.toggle();
        assert!(cam.enabled);
        cam.toggle();
        assert!(!cam.enabled);
    }

    #[test]
    fn orbit_changes_yaw_and_pitch() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        let yaw0 = cam.yaw_deg;
        let pitch0 = cam.pitch_deg;
        cam.orbit(30.0, 10.0);
        assert!((cam.yaw_deg - (yaw0 + 30.0)).abs() < 0.01);
        assert!((cam.pitch_deg - (pitch0 + 10.0)).abs() < 0.01);
    }

    #[test]
    fn orbit_yaw_wraps_at_360() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.yaw_deg = 350.0;
        cam.orbit(30.0, 0.0);
        assert!(cam.yaw_deg < 20.0, "yaw should wrap past 360, got {}", cam.yaw_deg);
    }

    #[test]
    fn orbit_pitch_is_clamped() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.orbit(0.0, 500.0);
        assert!(cam.pitch_deg <= 80.0, "pitch must clamp at 80, got {}", cam.pitch_deg);
        cam.orbit(0.0, -500.0);
        assert!(cam.pitch_deg >= 10.0, "pitch must clamp at 10, got {}", cam.pitch_deg);
    }

    #[test]
    fn zoom_scales_distance() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.zoom(2.0);
        assert!((cam.distance - 2.0).abs() < 0.01);
        cam.zoom(0.5);
        assert!((cam.distance - 1.0).abs() < 0.01);
    }

    #[test]
    fn zoom_clamped_to_range() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.zoom(100.0);
        assert!(cam.distance <= 10.0, "zoom must clamp at 10x, got {}", cam.distance);
        cam.zoom(0.0001);
        assert!(cam.distance >= 0.5, "zoom must clamp at 0.5x, got {}", cam.distance);
    }

    #[test]
    fn projection_toggle_switches_mode() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        assert_eq!(cam.projection, Projection::Isometric);
        cam.toggle_projection();
        assert_eq!(cam.projection, Projection::Perspective);
        cam.toggle_projection();
        assert_eq!(cam.projection, Projection::Isometric);
    }

    #[test]
    fn disabled_camera_ignores_input_transitions() {
        // Transitions while disabled must not corrupt the restore state:
        // toggling off and back on keeps the last debug viewpoint.
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.orbit(90.0, 0.0);
        let yaw = cam.yaw_deg;
        cam.toggle();
        assert!(!cam.enabled);
        cam.toggle();
        assert!(cam.enabled);
        assert!((cam.yaw_deg - yaw).abs() < 0.01, "state must survive toggle off/on");
    }
}
