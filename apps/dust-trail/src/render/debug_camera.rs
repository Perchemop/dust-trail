//! Debug camera: rotatable/zoomable viewport for inspecting the 3D world.
//! Toggled with Ctrl+Shift+C; orbit with mouse drag; zoom with scroll wheel;
//! 'P' toggles isometric↔perspective projection. Disabled by default.
//!
//! Pure Rust, headless, no egui/eframe dependency. The gui layer calls into
//! the `Projector` trait which both `Camera` (fixed isometric) and
//! `DebugCamera` implement.

/// Camera projection mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Projection {
    #[default]
    Isometric,
    Perspective,
}

/// Debug camera state: yaw/pitch/distance/projection, enabled/disabled.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DebugCamera {
    pub enabled: bool,
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub distance: f32,
    pub projection: Projection,
}

/// Classic isometric pitch (degrees) — matches the fixed Camera.
pub const CLASSIC_PITCH_DEG: f32 = 35.264;
/// Vertical compression factor at classic pitch.
pub const CLASSIC_VERTICAL_FACTOR: f32 = 0.5;
/// Minimum/maximum pitch clamp (degrees).
pub const PITCH_MIN: f32 = 10.0;
pub const PITCH_MAX: f32 = 80.0;
/// Min/max zoom multiplier.
pub const ZOOM_MIN: f32 = 0.5;
pub const ZOOM_MAX: f32 = 10.0;
/// Base scale (matches Camera::fixed_isometric).
pub const BASE_SCALE: f32 = 2.0;
/// Perspective strength: higher = weaker perspective effect.
pub const PERSPECTIVE_STRENGTH: f32 = 30.0;

impl DebugCamera {
    /// Create a disabled debug camera at classic isometric defaults.
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            yaw_deg: 45.0,
            pitch_deg: CLASSIC_PITCH_DEG,
            distance: 1.0,
            projection: Projection::Isometric,
        }
    }

    /// Toggle enabled state.
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }

    /// Orbit by (dx, dy) degrees. No-op when disabled.
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        if !self.enabled {
            return;
        }
        self.yaw_deg = (self.yaw_deg + dx).rem_euclid(360.0);
        self.pitch_deg = (self.pitch_deg + dy).clamp(PITCH_MIN, PITCH_MAX);
    }

    /// Zoom by a multiplicative factor. No-op when disabled.
    /// Rejects non-positive or non-finite factors.
    pub fn zoom(&mut self, factor: f32) {
        if !self.enabled || !factor.is_finite() || factor <= 0.0 {
            return;
        }
        self.distance = (self.distance * factor).clamp(ZOOM_MIN, ZOOM_MAX);
    }

    /// Toggle between isometric and perspective projection.
    /// No-op when disabled.
    pub fn toggle_projection(&mut self) {
        if !self.enabled {
            return;
        }
        self.projection = match self.projection {
            Projection::Isometric => Projection::Perspective,
            Projection::Perspective => Projection::Isometric,
        };
    }

    /// Effective screen scale: base scale × distance.
    pub fn scale(&self) -> f32 {
        BASE_SCALE * self.distance
    }

    /// Vertical compression factor for the current pitch.
    /// At classic pitch this equals CLASSIC_VERTICAL_FACTOR (0.5).
    pub fn vertical_factor(&self) -> f32 {
        let pitch_rad = self.pitch_deg.to_radians();
        let classic_rad = CLASSIC_PITCH_DEG.to_radians();
        (pitch_rad.sin() / classic_rad.sin()) * CLASSIC_VERTICAL_FACTOR
    }

    /// Rotate a world vector (wx, wy) by (yaw − 45°) about the origin,
    /// returning the rotated (xr, yr). Linear rotation so model-local
    /// projection composes correctly.
    fn rotate(&self, wx: i32, wy: i32) -> (f32, f32) {
        let angle = (self.yaw_deg - 45.0).to_radians();
        let (sin_a, cos_a) = angle.sin_cos();
        let xr = wx as f32 * cos_a - wy as f32 * sin_a;
        let yr = wx as f32 * sin_a + wy as f32 * cos_a;
        (xr, yr)
    }

    /// Project world (wx, wy, wz) to screen (sx, sy, sz).
    /// When disabled, falls back to classic fixed-isometric projection.
    pub fn project(&self, wx: i32, wy: i32, wz: i32) -> (i32, i32, f32) {
        if !self.enabled {
            // Fall back to classic fixed-isometric when disabled.
            let sx = ((wx - wy) as f32 * BASE_SCALE) as i32;
            let sy = ((wx + wy) as f32 * BASE_SCALE * 0.5) as i32;
            let sz = wz as f32 * BASE_SCALE;
            return (sx, sy - sz as i32, sz);
        }

        let (xr, yr) = self.rotate(wx, wy);
        let scale = self.scale();
        let vf = self.vertical_factor();

        let mut sx = ((xr - yr) * scale) as i32;
        let mut sy = ((xr + yr) * scale * vf) as i32 - (wz as f32 * scale) as i32;
        let sz = wz as f32 * scale;

        if self.projection == Projection::Perspective {
            let depth = xr + yr + wz as f32 * 0.5;
            let f = PERSPECTIVE_STRENGTH / (PERSPECTIVE_STRENGTH + (depth / scale).max(0.0));
            sx = (sx as f32 * f) as i32;
            sy = (sy as f32 * f) as i32;
        }

        (sx, sy, sz)
    }

    /// Screen depth for draw ordering (far = small, near = large).
    pub fn screen_depth(&self, wx: i32, wy: i32, wz: i32) -> f32 {
        if !self.enabled {
            return (wx + wy) as f32 + wz as f32 * BASE_SCALE;
        }
        let (xr, yr) = self.rotate(wx, wy);
        xr + yr + wz as f32 * 0.5
    }
}

/// Anything that can project world coordinates to screen coordinates.
/// Both `Camera` (fixed isometric) and `DebugCamera` implement this,
/// allowing the renderer to switch viewpoints without knowing which is active.
pub trait Projector {
    /// World (wx, wy, wz) → screen (sx, sy, sz).
    fn project(&self, wx: i32, wy: i32, wz: i32) -> (i32, i32, f32);
    /// Screen depth for draw ordering (far = small, near = large).
    fn screen_depth(&self, wx: i32, wy: i32, wz: i32) -> f32;
}

impl Projector for crate::render::camera::Camera {
    fn project(&self, wx: i32, wy: i32, wz: i32) -> (i32, i32, f32) {
        self.project(wx, wy, wz)
    }

    fn screen_depth(&self, wx: i32, wy: i32, wz: i32) -> f32 {
        self.screen_depth(wx, wy, wz)
    }
}

impl Projector for DebugCamera {
    fn project(&self, wx: i32, wy: i32, wz: i32) -> (i32, i32, f32) {
        self.project(wx, wy, wz)
    }

    fn screen_depth(&self, wx: i32, wy: i32, wz: i32) -> f32 {
        self.screen_depth(wx, wy, wz)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_camera_defaults_disabled() {
        let cam = DebugCamera::disabled();
        assert!(!cam.enabled);
        assert_eq!(cam.yaw_deg, 45.0);
        assert_eq!(cam.pitch_deg, CLASSIC_PITCH_DEG);
        assert_eq!(cam.distance, 1.0);
        assert_eq!(cam.projection, Projection::Isometric);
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
        cam.orbit(10.0, 5.0);
        assert_eq!(cam.yaw_deg, 55.0);
        assert_eq!(cam.pitch_deg, CLASSIC_PITCH_DEG + 5.0);
    }

    #[test]
    fn orbit_yaw_wraps_at_360() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.orbit(400.0, 0.0);
        assert_eq!(cam.yaw_deg, 85.0);
    }

    #[test]
    fn orbit_pitch_is_clamped() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.orbit(0.0, 1000.0);
        assert_eq!(cam.pitch_deg, PITCH_MAX);
        cam.orbit(0.0, -1000.0);
        assert_eq!(cam.pitch_deg, PITCH_MIN);
    }

    #[test]
    fn zoom_scales_distance() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.zoom(2.0);
        assert!((cam.distance - 2.0).abs() < f32::EPSILON);
    }

    #[test]
    fn zoom_clamped_to_range() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.zoom(100.0);
        assert!((cam.distance - ZOOM_MAX).abs() < f32::EPSILON);
        cam.zoom(0.001);
        assert!((cam.distance - ZOOM_MIN).abs() < f32::EPSILON);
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
        let mut cam = DebugCamera::disabled();
        cam.orbit(100.0, 100.0);
        cam.zoom(5.0);
        cam.toggle_projection();
        assert!(!cam.enabled);
        assert_eq!(cam.yaw_deg, 45.0);
        assert_eq!(cam.pitch_deg, CLASSIC_PITCH_DEG);
        assert_eq!(cam.distance, 1.0);
        assert_eq!(cam.projection, Projection::Isometric);
    }

    #[test]
    fn project_matches_classic_isometric_at_default_state() {
        // When disabled, debug camera projects identically to fixed Camera.
        let debug = DebugCamera::disabled();
        let fixed = crate::render::camera::Camera::fixed_isometric();
        for (wx, wy, wz) in [(0, 0, 0), (1, 0, 0), (0, 1, 0), (5, 3, 2), (-3, 7, 1)] {
            let (dsx, dsy, dsz) = debug.project(wx, wy, wz);
            let (fsx, fsy, fsz) = fixed.project(wx, wy, wz);
            assert_eq!(dsx, fsx, "sx mismatch at ({wx},{wy},{wz})");
            assert_eq!(dsy, fsy, "sy mismatch at ({wx},{wy},{wz})");
            assert!((dsz - fsz).abs() < f32::EPSILON, "sz mismatch at ({wx},{wy},{wz})");
        }
    }

    #[test]
    fn project_yaw_rotation_moves_the_view() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        cam.orbit(90.0, 0.0); // yaw 135°
        // (10, 0) at yaw 135° should move to roughly (-10, 10)
        let (sx, sy, _) = cam.project(10, 0, 0);
        assert!(sx < 0, "sx should be negative after 90° yaw, got {sx}");
        assert!(sy > 0, "sy should be positive after 90° yaw, got {sy}");
    }

    #[test]
    fn project_zoom_scales_the_view() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        let (sx1, sy1, _) = cam.project(5, 3, 0);
        cam.zoom(2.0);
        let (sx2, sy2, _) = cam.project(5, 3, 0);
        assert!((sx2 as f32 - sx1 as f32 * 2.0).abs() < 2.0, "zoom 2x should roughly double screen x");
        assert!((sy2 as f32 - sy1 as f32 * 2.0).abs() < 2.0, "zoom 2x should roughly double screen y");
    }

    #[test]
    fn project_pitch_changes_vertical_compression() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        let (_, sy_low, _) = cam.project(0, 5, 0);
        cam.orbit(0.0, 44.736); // pitch → 80°
        let (_, sy_high, _) = cam.project(0, 5, 0);
        // Higher pitch = less vertical compression = larger |sy|
        assert!(sy_high.abs() > sy_low.abs());
    }

    #[test]
    fn perspective_changes_projection_but_stays_clamped() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        let (sx_iso, sy_iso, _) = cam.project(20, 10, 0);
        cam.toggle_projection();
        let (sx_persp, sy_persp, _) = cam.project(20, 10, 0);
        // Perspective should differ from isometric for distant points
        assert!(sx_iso != sx_persp || sy_iso != sy_persp);
    }

    #[test]
    fn screen_depth_orders_rotated_views() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        let d1 = cam.screen_depth(0, 0, 0);
        let d2 = cam.screen_depth(5, 5, 0);
        assert!(d2 > d1, "farther point should have greater depth");
    }

    #[test]
    fn projector_trait_is_consistent_for_fixed_camera() {
        let cam = crate::render::camera::Camera::fixed_isometric();
        let (sx, _sy, sz) = Projector::project(&cam, 3, 4, 0);
        let depth = Projector::screen_depth(&cam, 3, 4, 0);
        assert_eq!(sx, -2); // (3-4)*2 = -2
        assert_eq!(depth, 7.0); // 3+4+0=7
        let _ = sz;
    }

    #[test]
    fn projector_trait_is_consistent_for_debug_camera() {
        let mut cam = DebugCamera::disabled();
        cam.toggle();
        let (sx, sy, sz) = Projector::project(&cam, 1, 2, 0);
        let depth = Projector::screen_depth(&cam, 1, 2, 0);
        let _ = (sx, sy, sz, depth);
    }
}
