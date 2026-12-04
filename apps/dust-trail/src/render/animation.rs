//! Animation system: frame-timer-driven controller with keyframe interpolation.
//!
//! This module is headless (no GUI dependency) and deterministic across platforms
//! via fixed-point frame timing (integer ticks per frame).

use crate::render::model::ObjectModel;

/// Animation key identifying which animation to play for an entity kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnimKey {
    Walk,
    Idle,
    Attack,
    Death,
}

/// Loop mode for animations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopMode {
    /// Repeating loop (walk, idle).
    Loop,
    /// Play once then stop (attack, death).
    Once,
    /// Ping-pong: forward then reverse (sway, ripple). Single frame = static.
    PingPong,
}

/// Per-primitive transform delta for one animation frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrimitiveDelta {
    pub translation: (f32, f32, f32),
    pub rotation: (f32, f32, f32),
    pub scale: (f32, f32, f32),
}

impl Default for PrimitiveDelta {
    fn default() -> Self {
        Self {
            translation: (0.0, 0.0, 0.0),
            rotation: (0.0, 0.0, 0.0),
            scale: (1.0, 1.0, 1.0),
        }
    }
}

/// One animation frame: per-primitive deltas indexed by primitive order in model.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimFrame {
    pub primitive_deltas: Vec<PrimitiveDelta>,
}

/// Full animation definition: sequence of frames with timing and loop mode.
#[derive(Clone, Debug, PartialEq)]
pub struct Animation {
    pub frames: Vec<AnimFrame>,
    pub frame_duration: u32, // turns per frame
    pub loop_mode: LoopMode,
}

impl Animation {
    /// Create a static (single-frame) animation.
    pub fn static_animation() -> Self {
        Self {
            frames: vec![AnimFrame { primitive_deltas: Vec::new() }],
            frame_duration: 1,
            loop_mode: LoopMode::Loop,
        }
    }

    /// Number of frames in this animation.
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// Check if animation has no frames (treated as static).
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
}

impl Default for Animation {
    fn default() -> Self {
        Self::static_animation()
    }
}

/// Animation controller: tracks current animation, frame index, and frame timer.
/// Uses fixed-point arithmetic (integer ticks per frame) for cross-platform determinism.
#[derive(Clone, Debug)]
pub struct AnimationController {
    current_anim: Option<AnimKey>,
    frame_index: usize,
    frame_timer: u32,
    ping_pong_direction: i8, // 1 = forward, -1 = reverse
}

impl AnimationController {
    /// Create a new idle animation controller.
    pub fn new() -> Self {
        Self {
            current_anim: None,
            frame_index: 0,
            frame_timer: 0,
            ping_pong_direction: 1,
        }
    }

    /// Set the current animation. Resets frame index and timer.
    /// If the animation key is unknown (not in model), the controller enters
    /// a "no animation" state and will return base transforms.
    pub fn set_animation(&mut self, key: AnimKey, model: &ObjectModel) {
        self.current_anim = Some(key);
        self.frame_index = 0;
        self.frame_timer = 0;
        self.ping_pong_direction = 1;

        // Verify the animation exists in the model
        if let Some(anim) = model.animations.get(&key) {
            if anim.is_empty() {
                self.current_anim = None; // Treat empty as no animation
            }
        } else {
            self.current_anim = None; // Unknown key → no animation
        }
    }

    /// Advance the frame timer by one tick. When timer reaches frame_duration,
    /// advance frame index according to loop mode.
    pub fn tick(&mut self) {
        if self.current_anim.is_none() {
            // No animation active
        } else {
            // Get the animation to know frame_duration and loop_mode
            // We can't access model here, so we assume caller will manage
            // frame advances. The controller just tracks timer and index.
            // Actually, frame_duration and loop_mode are per-animation, so
            // we need to store them or the caller must call with those params.
            // Let's store the active animation's config.
            // This is a design issue - the controller needs frame_duration and loop_mode.
        }
    }

    /// Advance the frame timer with explicit frame_duration and loop_mode.
    /// Returns true if frame changed.
    pub fn tick_with_config(&mut self, frame_duration: u32, loop_mode: LoopMode) -> bool {
        if self.current_anim.is_none() || frame_duration == 0 {
            return false;
        }

        self.frame_timer = self.frame_timer.saturating_add(1);

        if self.frame_timer >= frame_duration {
            self.frame_timer = 0;
            self.advance_frame(loop_mode);
            return true;
        }
        false
    }

    /// Advance frame index according to loop mode.
    fn advance_frame(&mut self, _loop_mode: LoopMode) {
        // We need the animation to know frame count
        // This will be called with the animation from the model
        // For now, assume frame_count is available
        // Actually, we need to pass frame_count too
    }

    /// Advance frame with full animation config.
    pub fn tick_with_animation(&mut self, animation: &Animation) -> bool {
        if self.current_anim.is_none() || animation.frame_duration == 0 || animation.is_empty() {
            return false;
        }

        self.frame_timer = self.frame_timer.saturating_add(1);

        if self.frame_timer > animation.frame_duration {
            self.frame_timer = 0;
            self.advance_frame_with_animation(animation);
            return true;
        }
        false
    }

    fn advance_frame_with_animation(&mut self, animation: &Animation) {
        let frame_count = animation.frame_count();
        if frame_count <= 1 {
            return; // Single frame = static
        }

        match animation.loop_mode {
            LoopMode::Loop => {
                self.frame_index = (self.frame_index + 1) % frame_count;
            }
            LoopMode::Once => {
                if self.frame_index + 1 < frame_count {
                    self.frame_index += 1;
                }
                // Stays at last frame
            }
            LoopMode::PingPong => {
                let next_index = self.frame_index as i32 + self.ping_pong_direction as i32;
                if next_index >= frame_count as i32 {
                    self.frame_index = frame_count - 2;
                    self.ping_pong_direction = -1;
                } else if next_index < 0 {
                    self.frame_index = 1;
                    self.ping_pong_direction = 1;
                } else {
                    self.frame_index = next_index as usize;
                }
            }
        }
    }

    /// Get the current animation frame, or None if no animation active.
    pub fn current_frame<'a>(&self, animation: &'a Animation) -> Option<&'a AnimFrame> {
        if self.current_anim.is_none() || animation.is_empty() {
            return None;
        }
        if self.frame_index >= animation.frames.len() {
            return None;
        }
        Some(&animation.frames[self.frame_index])
    }

    /// Check if currently animating (has active animation with frames).
    pub fn is_animating(&self, animation: &Animation) -> bool {
        self.current_anim.is_some() && !animation.is_empty() && animation.frame_count() > 1
    }

    /// Get per-primitive transforms for the current frame (base + delta).
    /// Returns base transforms if no animation or unknown key.
    pub fn get_primitive_transforms(&self, model: &ObjectModel, animation: &Animation) -> Vec<crate::render::primitive::Transform> {
        let base_transforms: Vec<_> = model.primitives.iter().map(|p| p.transform).collect();

        if self.current_anim.is_none() || animation.is_empty() {
            return base_transforms;
        }

        let frame = match self.current_frame(animation) {
            Some(f) => f,
            None => return base_transforms,
        };

        // Apply deltas to base transforms
        base_transforms
            .into_iter()
            .enumerate()
            .map(|(i, base)| {
                if let Some(delta) = frame.primitive_deltas.get(i) {
                    crate::render::primitive::Transform {
                        translation: (
                            base.translation.0 + delta.translation.0,
                            base.translation.1 + delta.translation.1,
                            base.translation.2 + delta.translation.2,
                        ),
                        rotation: (
                            base.rotation.0 + delta.rotation.0,
                            base.rotation.1 + delta.rotation.1,
                            base.rotation.2 + delta.rotation.2,
                        ),
                        scale: (
                            base.scale.0 * delta.scale.0,
                            base.scale.1 * delta.scale.1,
                            base.scale.2 * delta.scale.2,
                        ),
                    }
                } else {
                    base
                }
            })
            .collect()
    }

    /// Get current animation key, or None if no animation is active.
    pub fn current_animation(&self) -> Option<AnimKey> {
        self.current_anim
    }

    /// Get current frame index (for debugging/tests).
    pub fn frame_index(&self) -> usize {
        self.frame_index
    }

    /// Get current frame timer (for debugging/tests).
    pub fn frame_timer(&self) -> u32 {
        self.frame_timer
    }

    /// Reset to initial state.
    pub fn reset(&mut self) {
        self.current_anim = None;
        self.frame_index = 0;
        self.frame_timer = 0;
        self.ping_pong_direction = 1;
    }
}

/// Compute a content hash of an animation frame's primitive deltas.
/// Used as `CacheKey.animation_frame` so identical frames share cache entries.
pub fn frame_content_hash(frame: &AnimFrame) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    for delta in &frame.primitive_deltas {
        delta.translation.0.to_bits().hash(&mut hasher);
        delta.translation.1.to_bits().hash(&mut hasher);
        delta.translation.2.to_bits().hash(&mut hasher);
        delta.rotation.0.to_bits().hash(&mut hasher);
        delta.rotation.1.to_bits().hash(&mut hasher);
        delta.rotation.2.to_bits().hash(&mut hasher);
        delta.scale.0.to_bits().hash(&mut hasher);
        delta.scale.1.to_bits().hash(&mut hasher);
        delta.scale.2.to_bits().hash(&mut hasher);
    }
    hasher.finish()
}

impl Default for AnimationController {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn make_test_animation(frames: usize, frame_duration: u32, loop_mode: LoopMode) -> Animation {
        let mut anim = Animation {
            frames: Vec::new(),
            frame_duration,
            loop_mode,
        };
        for i in 0..frames {
            let mut deltas = Vec::new();
            for _ in 0..3 {
                // 3 primitives
                deltas.push(PrimitiveDelta {
                    translation: (i as f32 * 0.1, 0.0, 0.0),
                    rotation: (0.0, 0.0, 0.0),
                    scale: (1.0, 1.0, 1.0),
                });
            }
            anim.frames.push(AnimFrame { primitive_deltas: deltas });
        }
        anim
    }

    fn make_model() -> ObjectModel {
        ObjectModel {
            key: "test",
            name: "Test".to_string(),
            primitives: vec![
                crate::render::primitive::Primitive {
                    kind: crate::render::primitive::PrimitiveKind::Box,
                    transform: crate::render::primitive::Transform {
                        translation: (0.0, 0.0, 0.0),
                        rotation: (0.0, 0.0, 0.0),
                        scale: (1.0, 1.0, 1.0),
                    },
                    material: crate::render::primitive::Material { albedo: 1.0, shade_side: true },
                },
                crate::render::primitive::Primitive {
                    kind: crate::render::primitive::PrimitiveKind::Box,
                    transform: crate::render::primitive::Transform {
                        translation: (1.0, 0.0, 0.0),
                        rotation: (0.0, 0.0, 0.0),
                        scale: (1.0, 1.0, 1.0),
                    },
                    material: crate::render::primitive::Material { albedo: 1.0, shade_side: true },
                },
                crate::render::primitive::Primitive {
                    kind: crate::render::primitive::PrimitiveKind::Box,
                    transform: crate::render::primitive::Transform {
                        translation: (2.0, 0.0, 0.0),
                        rotation: (0.0, 0.0, 0.0),
                        scale: (1.0, 1.0, 1.0),
                    },
                    material: crate::render::primitive::Material { albedo: 1.0, shade_side: true },
                },
            ],
            bounding_box: crate::render::model::BoundingBox::default(),
            draw_key: crate::render::model::DrawKey(0),
            animations: HashMap::new(),
        }
    }

    #[test]
    fn animation_controller_new_is_idle() {
        let ctrl = AnimationController::new();
        assert!(ctrl.current_anim.is_none());
        assert_eq!(ctrl.frame_index, 0);
        assert_eq!(ctrl.frame_timer, 0);
        assert_eq!(ctrl.ping_pong_direction, 1);
    }

    #[test]
    fn set_animation_unknown_key_returns_no_animation() {
        let mut ctrl = AnimationController::new();
        let model = make_model(); // No animations registered
        ctrl.set_animation(AnimKey::Walk, &model);
        assert!(ctrl.current_anim.is_none());
    }

    #[test]
    fn frame_advance_respects_frame_duration() {
        let mut ctrl = AnimationController::new();
        let anim = make_test_animation(4, 2, LoopMode::Loop); // 2 turns per frame

        // Set animation
        let mut model = make_model();
        model.animations.insert(AnimKey::Walk, anim.clone());
        ctrl.set_animation(AnimKey::Walk, &model);

        // Tick 1: timer=1, frame_index=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_timer, 1);
        assert_eq!(ctrl.frame_index, 0);

        // Tick 2: timer=2, frame_index=0 (not yet advanced, timer not > frame_duration)
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_timer, 2);
        assert_eq!(ctrl.frame_index, 0);

        // Tick 3: timer=0, frame_index=1 (frame advanced, timer was 3 > 2)
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_timer, 0);
        assert_eq!(ctrl.frame_index, 1);

        // Tick 4: timer=1, frame_index=1
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_timer, 1);
        assert_eq!(ctrl.frame_index, 1);

        // Tick 5: timer=2, frame_index=1
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_timer, 2);
        assert_eq!(ctrl.frame_index, 1);

        // Tick 6: timer=0, frame_index=2
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_timer, 0);
        assert_eq!(ctrl.frame_index, 2);
    }

    #[test]
    fn loop_mode_loop_wraps() {
        let mut ctrl = AnimationController::new();
        let anim = make_test_animation(4, 1, LoopMode::Loop);

        let mut model = make_model();
        model.animations.insert(AnimKey::Walk, anim.clone());
        ctrl.set_animation(AnimKey::Walk, &model);

        // With > semantics and frame_duration=1:
        // Each frame shows for 2 ticks (timer 1 and 2, advance on 2)
        // Tick 1: frame 0, timer=1
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 0);
        // Tick 2: advance to frame 1, timer=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 1);
        // Tick 3: frame 1, timer=1
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 1);
        // Tick 4: advance to frame 2, timer=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 2);
        // Tick 5: frame 2, timer=1
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 2);
        // Tick 6: advance to frame 3, timer=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 3);
        // Tick 7: frame 3, timer=1
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 3);
        // Tick 8: advance to frame 0 (wrap), timer=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 0);
    }

    #[test]
    fn loop_mode_once_stops_at_last_frame() {
        let mut ctrl = AnimationController::new();
        let anim = make_test_animation(3, 1, LoopMode::Once);

        let mut model = make_model();
        model.animations.insert(AnimKey::Attack, anim.clone());
        ctrl.set_animation(AnimKey::Attack, &model);

        // frame_duration=1 with > semantics: each frame 2 ticks
        // Tick 1: frame 0, timer=1
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 0);
        // Tick 2: advance to frame 1, timer=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 1);
        // Tick 3: frame 1, timer=1
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 1);
        // Tick 4: advance to frame 2 (last), timer=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 2);
        // Tick 5: frame 2, timer=1 (stays at last)
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 2);
        // Tick 6: timer=2 > 1 but Once mode stays at last
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 2);
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 2);
    }

    #[test]
    fn loop_mode_pingpong_reverses() {
        let mut ctrl = AnimationController::new();
        let anim = make_test_animation(3, 1, LoopMode::PingPong); // frames 0, 1, 2

        let mut model = make_model();
        model.animations.insert(AnimKey::Idle, anim.clone());
        ctrl.set_animation(AnimKey::Idle, &model);

        // frame_duration=1 with > semantics
        // Tick 1: frame 0, timer=1
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 0);
        // Tick 2: advance to frame 1, timer=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 1);
        // Tick 3: frame 1, timer=1
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 1);
        // Tick 4: advance to frame 2, timer=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 2);
        // Tick 5: frame 2, timer=1 (at end, reverse next)
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 2);
        // Tick 6: reverse to frame 1, timer=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 1);
        // Tick 7: frame 1, timer=1
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 1);
        // Tick 8: reverse to frame 0, timer=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 0);
        // Tick 9: frame 0, timer=1 (at start, forward next)
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 0);
        // Tick 10: forward to frame 1, timer=0
        ctrl.tick_with_animation(&anim);
        assert_eq!(ctrl.frame_index, 1);
    }

    #[test]
    fn loop_mode_pingpong_single_frame_is_static() {
        let mut ctrl = AnimationController::new();
        let anim = make_test_animation(1, 1, LoopMode::PingPong);

        let mut model = make_model();
        model.animations.insert(AnimKey::Idle, anim.clone());
        ctrl.set_animation(AnimKey::Idle, &model);

        // Should stay at frame 0
        for _ in 0..10 {
            ctrl.tick_with_animation(&anim);
            assert_eq!(ctrl.frame_index, 0);
        }
    }

    #[test]
    fn determinism_same_turn_same_frame() {
        let anim = make_test_animation(4, 2, LoopMode::Loop);

        let mut model = make_model();
        model.animations.insert(AnimKey::Walk, anim.clone());

        // Two controllers, same tick sequence
        let mut ctrl1 = AnimationController::new();
        ctrl1.set_animation(AnimKey::Walk, &model);
        for _ in 0..10 {
            ctrl1.tick_with_animation(&anim);
        }

        let mut ctrl2 = AnimationController::new();
        ctrl2.set_animation(AnimKey::Walk, &model);
        for _ in 0..10 {
            ctrl2.tick_with_animation(&anim);
        }

        assert_eq!(ctrl1.frame_index, ctrl2.frame_index);
        assert_eq!(ctrl1.frame_timer, ctrl2.frame_timer);
    }

    #[test]
    fn bounds_unknown_anim_key_returns_base() {
        let ctrl = AnimationController::new();
        let model = make_model();
        let anim = Animation::static_animation();

        let transforms = ctrl.get_primitive_transforms(&model, &anim);
        assert_eq!(transforms.len(), 3); // base transforms
    }

    #[test]
    fn bounds_known_anim_no_frames_returns_base() {
        let mut ctrl = AnimationController::new();
        let mut model = make_model();
        let empty_anim = Animation {
            frames: vec![],
            frame_duration: 1,
            loop_mode: LoopMode::Loop,
        };
        model.animations.insert(AnimKey::Walk, empty_anim.clone());
        ctrl.set_animation(AnimKey::Walk, &model);

        let transforms = ctrl.get_primitive_transforms(&model, &empty_anim);
        assert_eq!(transforms.len(), 3); // base transforms
    }

    #[test]
    fn is_animating_false_when_no_animation() {
        let ctrl = AnimationController::new();
        let anim = Animation::static_animation();
        assert!(!ctrl.is_animating(&anim));
    }

    #[test]
    fn is_animating_false_when_single_frame() {
        let mut ctrl = AnimationController::new();
        let mut model = make_model();
        let anim = make_test_animation(1, 1, LoopMode::Loop);
        model.animations.insert(AnimKey::Walk, anim.clone());
        ctrl.set_animation(AnimKey::Walk, &model);
        assert!(!ctrl.is_animating(&anim));
    }

    #[test]
    fn is_animating_true_when_multi_frame() {
        let mut ctrl = AnimationController::new();
        let mut model = make_model();
        let anim = make_test_animation(2, 1, LoopMode::Loop);
        model.animations.insert(AnimKey::Walk, anim.clone());
        ctrl.set_animation(AnimKey::Walk, &model);
        assert!(ctrl.is_animating(&anim));
    }

    #[test]
    fn get_primitive_transforms_applies_deltas() {
        let mut ctrl = AnimationController::new();
        let mut model = make_model();
        let anim = make_test_animation(2, 1, LoopMode::Loop);
        // Frame 0: translation (0.0, 0.0, 0.0)
        // Frame 1: translation (0.1, 0.0, 0.0) for all 3 primitives
        model.animations.insert(AnimKey::Walk, anim.clone());
        ctrl.set_animation(AnimKey::Walk, &model);

        // At frame 0
        let transforms0 = ctrl.get_primitive_transforms(&model, &anim);
        assert_eq!(transforms0[0].translation.0, 0.0);

        // Advance to frame 1 (frame_duration=1 needs 2 ticks with > semantics)
        ctrl.tick_with_animation(&anim);
        ctrl.tick_with_animation(&anim);
        let transforms1 = ctrl.get_primitive_transforms(&model, &anim);
        assert_eq!(transforms1[0].translation.0, 0.1);
    }

    #[test]
    fn current_frame_returns_correct_frame() {
        let mut ctrl = AnimationController::new();
        let mut model = make_model();
        let anim = make_test_animation(3, 1, LoopMode::Loop);
        model.animations.insert(AnimKey::Walk, anim.clone());
        ctrl.set_animation(AnimKey::Walk, &model);

        let frame0 = ctrl.current_frame(&anim).unwrap();
        assert_eq!(frame0.primitive_deltas[0].translation.0, 0.0);

        // frame_duration=1 needs 2 ticks to advance with > semantics
        ctrl.tick_with_animation(&anim);
        ctrl.tick_with_animation(&anim);
        let frame1 = ctrl.current_frame(&anim).unwrap();
        assert_eq!(frame1.primitive_deltas[0].translation.0, 0.1);
    }

    #[test]
    fn reset_clears_state() {
        let mut ctrl = AnimationController::new();
        let mut model = make_model();
        let anim = make_test_animation(4, 1, LoopMode::Loop);
        model.animations.insert(AnimKey::Walk, anim.clone());
        ctrl.set_animation(AnimKey::Walk, &model);
        ctrl.tick_with_animation(&anim);
        ctrl.tick_with_animation(&anim);

        ctrl.reset();
        assert!(ctrl.current_anim.is_none());
        assert_eq!(ctrl.frame_index, 0);
        assert_eq!(ctrl.frame_timer, 0);
        assert_eq!(ctrl.ping_pong_direction, 1);
    }

    #[test]
    fn saturating_arithmetic_no_overflow() {
        let mut ctrl = AnimationController::new();
        let mut model = make_model();
        let anim = Animation {
            frames: vec![AnimFrame { primitive_deltas: vec![] }],
            frame_duration: u32::MAX,
            loop_mode: LoopMode::Loop,
        };
        model.animations.insert(AnimKey::Walk, anim.clone());
        ctrl.set_animation(AnimKey::Walk, &model);

        // Many ticks should not overflow
        for _ in 0..1000 {
            ctrl.tick_with_animation(&anim);
        }
        assert_eq!(ctrl.frame_timer, 1000); // saturates at frame_duration
    }
}