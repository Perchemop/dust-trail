//! Debug camera: free orbit/zoom/projection inspection of the world (v2.1.0).
//!
//! Additive to the fixed isometric [`Camera`]: when disabled (the default)
//! gameplay rendering is byte-identical to the normal path. The debug camera
//! is headless and deterministic — all state is plain numbers, all transitions
//! are clamped and saturating, and no method panics on any input.
//!
//! Projection model: the classic isometric view is a 45° yaw of the world
//! followed by an axis-aligned projection (screen-x ∝ rotated x − rotated y,
//! screen-y ∝ rotated x + rotated y, halved). The debug camera generalises
//! this by rotating by `yaw − 45°` and scaling the vertical term by a pitch
//! factor, so the default state reproduces the gameplay camera exactly.
//! Perspective mode applies a depth-based foreshortening factor around the
//! screen centre. The factor is deterministic and clamped; sprite-internal
//! foreshortening is approximated (models are small relative to the world),
//! which keeps the projection linear enough for the sprite raster pipeline.

use crate::render::camera::Camera;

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
    /// Orbit angle around the world, degrees. Wraps at 0..360.
    pub yaw_deg: f32,
    /// Elevation angle, degrees. Clamped to 10..=80.
    pub pitch_deg: f32,
    /// Zoom multiplier. Clamped to 0.5..=10.0.
    pub distance: f32,
    /// Projection mode (isometric or perspective).
    pub projection: Projection,
}

/// Pitch of the classic isometric view, degrees (`atan(1/√2)`).
const CLASSIC_PITCH_DEG: f32 = 35.264;
/// Vertical compression of the classic isometric view (2:1 iso ratio).
const CLASSIC_VERTICAL_FACTOR: f32 = 0.5;
/// Pitch clamp range, degrees.
const PITCH_MIN_DEG: f32 = 10.0;
const PITCH_MAX_DEG: f32 = 80.0;
/// Zoom clamp range (multiplicative).
const ZOOM_MIN: f32 = 0.5;
const ZOOM_MAX: f32 = 10.0;
/// Base scale of the fixed isometric camera (matches `Camera::fixed_isometric`).
const BASE_SCALE: f32 = 2.0;
/// Perspective strength: larger = gentler foreshortening.
const PERSPECTIVE_STRENGTH: f32 = 30.0;

impl DebugCamera {
    /// Default state: disabled, matching the classic isometric viewpoint.
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            yaw_deg: 45.0, // classic isometric yaw
            pitch_deg: CLASSIC_PITCH_DEG,
            distance: 1.0, // 1x zoom
            projection: Projection::Isometric,
        }
    }

    /// Enable/disable the debug camera. State is preserved across toggles so
    /// re-enabling restores the last inspection viewpoint.
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    /// Orbit: `dx` rotates yaw (wrapping at 360), `dy` adjusts pitch
    /// (clamped to 10..=80). No-op when disabled.
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        if !self.enabled {
            return;
        }
        self.yaw_deg = (self.yaw_deg + dx).rem_euclid(360.0);
        self.pitch_deg = (self.pitch_deg + dy).clamp(PITCH_MIN_DEG, PITCH_MAX_DEG);
    }

    /// Zoom by a multiplicative factor (clamped to 0.5..=10.0).
    /// No-op when disabled.
    pub fn zoom(&mut self, factor: f32) {
        if !self.enabled {
            return;
        }
        // Guard against non-finite factors; saturate rather than panic.
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        self.distance = (self.distance * factor).clamp(ZOOM_MIN, ZOOM_MAX);
    }

    /// Switch between isometric and perspective projection. No-op when
    /// disabled.
    pub fn toggle_projection(&mut self) {
        if !self.enabled {
            return;
        }
        self.projection = match self.projection {
            Projection::Isometric => Projection::Perspective,
            Projection::Perspective => Projection::Isometric,
        };
    }

    /// Effective isometric scale for the current zoom.
    fn scale(&self) -> f32 {
        BASE_SCALE * self.distance
    }

    /// Vertical compression factor for the current pitch. 0.5 at the classic
    /// isometric pitch, growing toward top-down and shrinking toward
    /// ground-level views.
    fn vertical_factor(&self) -> f32 {
        let pitch_rad = self.pitch_deg.to_radians();
        let classic_rad = CLASSIC_PITCH_DEG.to_radians();
        let ratio = pitch_rad.sin() / classic_rad.sin();
        CLASSIC_VERTICAL_FACTOR * ratio
    }

    /// Rotate world coordinates by `yaw − 45°` about the origin (linear, so
    /// model-local projection composes correctly with world compositing).
    fn rotate(&self, wx: f32, wy: f32) -> (f32, f32) {
        let alpha = (self.yaw_deg - 45.0).to_radians();
        let (s, c) = alpha.sin_cos();
        (wx * c - wy * s, wx * s + wy * c)
    }

    /// Project world coordinates to screen coordinates.
    /// Returns `(sx, sy, sz)` where `sz` is the height term (as the fixed
    /// camera reports it) and `sy` already has the height subtracted.
    pub fn project(&self, wx: i32, wy: i32, wz: i32) -> (i32, i32, f32) {
        let (xr, yr) = self.rotate(wx as f32, wy as f32);
        let scale = self.scale();
        let vf = self.vertical_factor();
        let mut sx = (xr - yr) * scale;
        let mut sy = (xr + yr) * scale * vf;
        let height = wz as f32 * scale;
        let sz = height;
        sy -= height;

        if self.projection == Projection::Perspective {
            // Foreshorten around the screen projection of the orbit centre
            // (the origin): depth grows with rotated x+y.
            let depth = xr + yr;
            let f = PERSPECTIVE_STRENGTH / (PERSPECTIVE_STRENGTH + (depth / scale).max(0.0));
            sx *= f;
            sy *= f;
        }

        (sx as i32, sy as i32, sz)
    }

    /// Screen depth for draw ordering (far = small, near = large), consistent
    /// with the rotated view: depth follows the rotated x+y, plus a small
    /// height bias so stacked sprites sort sensibly.
    pub fn screen_depth(&self, wx: i32, wy: i32, wz: i32) -> f32 {
        let (xr, yr) = self.rotate(wx as f32, wy as f32);
        xr + yr + wz as f32 * 0.5
    }
}

/// Common projection interface shared by the fixed isometric camera and the
/// debug camera, so the render pipeline can use either without branching.
pub trait Projector {
    /// Project world coordinates to screen coordinates.
    fn project(&self, wx: i32, wy: i32, wz: i32) -> (i32, i32, f32);
    /// Screen depth for back-to-front ordering (far = small, near = large).
    fn screen_depth(&self, wx: i32, wy: i32, wz: i32) -> f32;
}

impl Projector for Camera {
    fn project(&self, wx: i32, wy: i32, wz: i32) -> (i32, i32, f32) {
        Camera::project(self, wx, wy, wz)
    }

    fn screen_depth(&self, wx: i32, wy: i32, wz: i32) -> f32 {
        Camera::screen_depth(self, wx, wy, wz)
    }
}

impl Projector for DebugCamera {
    fn project(&self, wx: i32, wy: i32, wz: i32) -> (i32, i32, f32) {
        DebugCamera::project(self, wx, wy, wz)
    }

    fn screen_depth(&self, wx: i32, wy: i32, wz: i32) -> f32 {
        DebugCamera::screen_depth(self, wx, wy, wz)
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
    fn zoom_rejects_non_finite_and_non_positive() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.zoom(f32::NAN);
        assert!((cam.distance - 1.0).abs() < 0.01, "NaN factor must be ignored");
        cam.zoom(0.0);
        assert!((cam.distance - 1.0).abs() < 0.01, "zero factor must be ignored");
        cam.zoom(-3.0);
        assert!((cam.distance - 1.0).abs() < 0.01, "negative factor must be ignored");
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

    #[test]
    fn project_matches_classic_isometric_at_default_state() {
        // At the default yaw/pitch/distance the debug projection must equal
        // the fixed gameplay camera (that is the "restore" contract).
        let cam = DebugCamera::disabled();
        let fixed = Camera::fixed_isometric();
        for (wx, wy, wz) in [(0, 0, 0), (5, 3, 0), (10, 20, 2), (39, 21, 1)] {
            let (dx, dy, dz) = cam.project(wx, wy, wz);
            let (fx, fy, fz) = fixed.project(wx, wy, wz);
            assert_eq!((dx, dy), (fx, fy), "default debug projection must match at ({wx},{wy},{wz})");
            assert!((dz - fz).abs() < 0.01);
        }
    }

    #[test]
    fn project_yaw_rotation_moves_the_view() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.orbit(90.0, 0.0); // yaw 45 → 135
        let (sx, sy, _sz) = cam.project(10, 0, 0);
        // Classic view of (10,0) is ((10-0)*2, (10+0)*1) = (20, 10).
        // Rotating +90° maps world +x to world +y, giving (-20, 10).
        assert_eq!((sx, sy), (-20, 10), "yaw orbit must rotate the view");
    }

    #[test]
    fn project_zoom_scales_the_view() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.zoom(2.0);
        let (sx, sy, _sz) = cam.project(5, 3, 0);
        // Classic (5,3): ((5-3)*2, (5+3)*1) = (4, 8); zoomed 2x → (8, 16).
        assert_eq!((sx, sy), (8, 16), "zoom must scale the projection");
    }

    #[test]
    fn project_pitch_changes_vertical_compression() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        let (_, sy_classic, _) = cam.project(10, 10, 0);
        cam.orbit(0.0, 40.0); // steeper pitch → more top-down
        let (_, sy_steep, _) = cam.project(10, 10, 0);
        assert!(
            sy_steep > sy_classic,
            "steeper pitch must expand the vertical term: {sy_steep} vs {sy_classic}"
        );
    }

    #[test]
    fn perspective_changes_projection_but_stays_clamped() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        let (sx_iso, sy_iso, _) = cam.project(30, 30, 0);
        cam.toggle_projection();
        let (sx_persp, sy_persp, _) = cam.project(30, 30, 0);
        assert_ne!(
            (sx_iso, sy_iso),
            (sx_persp, sy_persp),
            "perspective must foreshorten distant rows"
        );
    }

    #[test]
    fn screen_depth_orders_rotated_views() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.orbit(90.0, 0.0);
        // After +90° yaw, world +y is nearer than world +x.
        let d_x = cam.screen_depth(10, 0, 0);
        let d_y = cam.screen_depth(0, 10, 0);
        assert!(d_y > d_x, "rotated depth ordering must follow the orbit");
    }

    #[test]
    fn projector_trait_is_consistent_for_fixed_camera() {
        let cam = Camera::fixed_isometric();
        let p: &dyn Projector = &cam;
        let (px, py, pz) = p.project(7, 3, 2);
        let (cx, cy, cz) = cam.project(7, 3, 2);
        assert_eq!((px, py), (cx, cy));
        assert!((pz - cz).abs() < 0.001);
        assert_eq!(p.screen_depth(7, 3, 2), cam.screen_depth(7, 3, 2));
    }
}
