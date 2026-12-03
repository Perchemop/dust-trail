//! ObjectModel and ModelRegistry: maps game entity kinds to 3D models.

use crate::render::animation::{AnimKey, Animation, AnimFrame, LoopMode, PrimitiveDelta, AnimationController};
use crate::render::primitive::{Material, Primitive, PrimitiveKind, Transform};
use std::collections::HashMap;

/// Stable identifier for a model (e.g., "tree_oak", "player").
pub type ModelKey = &'static str;

/// Draw ordering hint for composite (lower = drawn first/farther).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DrawKey(pub i32);

/// Bounding box in object space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundingBox {
    pub min: (f32, f32, f32),
    pub max: (f32, f32, f32),
}

impl Default for BoundingBox {
    fn default() -> Self {
        Self {
            min: (f32::INFINITY, f32::INFINITY, f32::INFINITY),
            max: (f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
        }
    }
}

/// A named set of primitives forming one renderable object.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectModel {
    pub key: ModelKey,
    pub name: String,
    pub primitives: Vec<Primitive>,
    pub bounding_box: BoundingBox,
    pub draw_key: DrawKey,
    pub animations: HashMap<AnimKey, Animation>,
}

impl ObjectModel {
    /// Returns base primitives with animation deltas applied for current frame.
    pub fn animated_primitives(&self, controller: &AnimationController) -> Vec<Primitive> {
        let base_primitives = self.primitives.clone();

        if let Some(current_anim) = controller.current_animation() {
            if let Some(animation) = self.animations.get(&current_anim) {
                if !animation.is_empty() {
                    if let Some(frame) = controller.current_frame(animation) {
                        // Apply deltas to base primitives
                        return base_primitives
                            .into_iter()
                            .enumerate()
                            .map(|(i, mut primitive)| {
                                if let Some(delta) = frame.primitive_deltas.get(i) {
                                    primitive.transform.translation.0 += delta.translation.0;
                                    primitive.transform.translation.1 += delta.translation.1;
                                    primitive.transform.translation.2 += delta.translation.2;
                                    primitive.transform.rotation.0 += delta.rotation.0;
                                    primitive.transform.rotation.1 += delta.rotation.1;
                                    primitive.transform.rotation.2 += delta.rotation.2;
                                    primitive.transform.scale.0 *= delta.scale.0;
                                    primitive.transform.scale.1 *= delta.scale.1;
                                    primitive.transform.scale.2 *= delta.scale.2;
                                }
                                primitive
                            })
                            .collect();
                    }
                }
            }
        }
        base_primitives
    }
}

/// Game entity kinds that need models.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntityKind {
    Tree,
    Shrub,
    Cactus,
    Rock,
    Water,
    Barn,
    Player,
    Sheriff,
    Deputy,
    Outlaw,
    Loot,
    Horse,
    House,
    Saloon,
    SheriffOffice,
    Sign,
    Fence,
    Barrel,
    Crate,
    Well,
    /// New v2.1.0 world prop (T-301): wandering cattle.
    Cow,
}

impl EntityKind {
    /// Get all entity kinds that need models.
    pub fn all() -> &'static [EntityKind] {
        &[
            EntityKind::Tree,
            EntityKind::Shrub,
            EntityKind::Cactus,
            EntityKind::Rock,
            EntityKind::Water,
            EntityKind::Barn,
            EntityKind::Player,
            EntityKind::Sheriff,
            EntityKind::Deputy,
            EntityKind::Outlaw,
            EntityKind::Loot,
            EntityKind::Horse,
            EntityKind::House,
            EntityKind::Saloon,
            EntityKind::SheriffOffice,
            EntityKind::Sign,
            EntityKind::Fence,
            EntityKind::Barrel,
            EntityKind::Crate,
            EntityKind::Well,
            EntityKind::Cow,
        ]
    }

    /// Map a legacy generic `Building` tile to a renderable entity kind.
    /// Old saves carry the undifferentiated `TileType::Building`; they render
    /// as a House (v2.1.0 keeps the variant for save compatibility).
    pub fn for_legacy_building() -> EntityKind {
        EntityKind::House
    }
}

/// Registry mapping game entity kinds to models.
#[derive(Debug)]
pub struct ModelRegistry {
    models: HashMap<EntityKind, ModelKey>,
    definitions: HashMap<ModelKey, ObjectModel>,
    placeholder: ObjectModel,
}

impl Default for ModelRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ModelRegistry {
    pub fn new() -> Self {
        let placeholder = ObjectModel {
            key: "placeholder",
            name: "Placeholder".to_string(),
            primitives: Vec::new(),
            bounding_box: BoundingBox::default(),
            draw_key: DrawKey(0),
            animations: HashMap::new(),
        };
        Self {
            models: HashMap::new(),
            definitions: HashMap::new(),
            placeholder,
        }
    }

    /// Register a model under an entity kind. Returns error if key already registered.
    pub fn register(&mut self, kind: EntityKind, model: ObjectModel) -> Result<(), String> {
        if self.models.contains_key(&kind) {
            return Err(format!("Model already registered for {:?}", kind));
        }
        let key = model.key;
        self.definitions.insert(key, model.clone());
        self.models.insert(kind, key);
        Ok(())
    }

    /// Look up the model for an entity kind. Returns the placeholder if unknown — never panics.
    pub fn model_for(&self, kind: EntityKind) -> &ObjectModel {
        if let Some(key) = self.models.get(&kind) {
            if let Some(model) = self.definitions.get(key) {
                return model;
            }
        }
        // Unknown kind → placeholder (logs at debug level in practice)
        &self.placeholder
    }

    /// Get the placeholder model.
    pub fn placeholder(&self) -> &ObjectModel {
        &self.placeholder
    }

    /// Check if a kind is registered.
    pub fn contains(&self, kind: EntityKind) -> bool {
        self.models.contains_key(&kind)
    }

    /// Set the animations map for an already-registered model.
    pub fn set_animations(
        &mut self,
        kind: EntityKind,
        animations: HashMap<AnimKey, Animation>,
    ) -> Result<(), String> {
        if let Some(key) = self.models.get(&kind) {
            if let Some(model) = self.definitions.get_mut(key) {
                model.animations = animations;
                return Ok(());
            }
        }
        Err(format!("No model registered for {:?}", kind))
    }
}


/// Shorthand constructor for one primitive of a model (T-301 content set).
fn prim(kind: PrimitiveKind, at: (f32, f32, f32), scale: (f32, f32, f32), albedo: f32) -> Primitive {
    Primitive {
        kind,
        transform: Transform {
            translation: at,
            rotation: (0.0, 0.0, 0.0),
            scale,
        },
        material: Material {
            albedo,
            shade_side: true,
        },
    }
}

/// Build the standard v2.1.0 model registry: all 21 entity kinds, each composed
/// of at least 5 primitives (T-301 "full 3D content set").
///
/// Pure and headless — no GUI dependency — so the content-set completeness
/// tests run in the default-feature CI pass.
///
/// Water note (T-301 AC): `Water` remains a **flat terrain tile** in the world
/// (`TileType::Water` is never routed through the 3D sprite path); the
/// registered model below is a ripple-pond surface kept for registry
/// completeness and exercised by the content-set tests.
pub fn standard_registry() -> ModelRegistry {
    let mut registry = ModelRegistry::new();

    // Tree: trunk cylinder + 3 canopy ellipsoids + 2 branch boxes.
    registry
        .register(
            EntityKind::Tree,
            ObjectModel {
                key: "tree_oak",
                name: "Oak Tree".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 0.0), (0.4, 0.4, 3.0), 0.4),
                    prim(PrimitiveKind::Ellipsoid, (0.0, 0.0, 3.4), (2.4, 2.4, 1.8), 0.7),
                    prim(PrimitiveKind::Ellipsoid, (-1.0, 0.6, 2.6), (1.4, 1.4, 1.0), 0.65),
                    prim(PrimitiveKind::Ellipsoid, (1.0, -0.6, 2.8), (1.3, 1.3, 1.0), 0.6),
                    prim(PrimitiveKind::Box, (0.9, 0.4, 1.8), (1.2, 0.2, 0.2), 0.45),
                    prim(PrimitiveKind::Box, (-0.8, -0.4, 2.2), (1.0, 0.2, 0.2), 0.45),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(10),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Shrub: 3 leaf clumps + 2 stems.
    registry
        .register(
            EntityKind::Shrub,
            ObjectModel {
                key: "shrub",
                name: "Shrub".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 0.0), (0.12, 0.12, 0.6), 0.4),
                    prim(PrimitiveKind::Cylinder, (0.3, -0.2, 0.0), (0.1, 0.1, 0.5), 0.4),
                    prim(PrimitiveKind::Ellipsoid, (0.0, 0.0, 0.8), (1.0, 1.0, 0.7), 0.65),
                    prim(PrimitiveKind::Ellipsoid, (0.5, -0.3, 0.6), (0.7, 0.7, 0.5), 0.6),
                    prim(PrimitiveKind::Ellipsoid, (-0.4, 0.3, 0.7), (0.6, 0.6, 0.45), 0.7),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(5),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Cactus: main column + 2 arms (elbow + upright).
    registry
        .register(
            EntityKind::Cactus,
            ObjectModel {
                key: "cactus",
                name: "Cactus".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 0.0), (0.35, 0.35, 2.6), 0.5),
                    prim(PrimitiveKind::Cylinder, (0.65, 0.0, 1.0), (0.5, 0.25, 0.25), 0.5),
                    prim(PrimitiveKind::Cylinder, (0.9, 0.0, 1.45), (0.22, 0.22, 0.9), 0.5),
                    prim(PrimitiveKind::Cylinder, (-0.65, 0.0, 0.7), (0.45, 0.22, 0.22), 0.5),
                    prim(PrimitiveKind::Cylinder, (-0.85, 0.0, 1.1), (0.2, 0.2, 0.7), 0.5),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(5),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Rock: boulder cluster (3 ellipsoids + 2 slab boxes).
    registry
        .register(
            EntityKind::Rock,
            ObjectModel {
                key: "rock",
                name: "Rock".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Ellipsoid, (0.0, 0.0, 0.2), (0.9, 0.8, 0.5), 0.45),
                    prim(PrimitiveKind::Ellipsoid, (0.5, 0.3, 0.12), (0.5, 0.45, 0.3), 0.4),
                    prim(PrimitiveKind::Ellipsoid, (-0.45, -0.25, 0.1), (0.45, 0.4, 0.28), 0.5),
                    prim(PrimitiveKind::Box, (0.0, 0.4, 0.06), (0.6, 0.3, 0.15), 0.42),
                    prim(PrimitiveKind::Box, (-0.3, 0.1, 0.04), (0.4, 0.5, 0.1), 0.38),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(2),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Water: ripple pond surface (see module doc: tile stays flat; model kept
    // for registry completeness).
    registry
        .register(
            EntityKind::Water,
            ObjectModel {
                key: "water",
                name: "Water".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Ellipsoid, (0.0, 0.0, 0.0), (2.0, 2.0, 0.15), 0.8),
                    prim(PrimitiveKind::Ellipsoid, (0.7, 0.4, 0.03), (0.9, 0.7, 0.08), 0.85),
                    prim(PrimitiveKind::Ellipsoid, (-0.6, -0.5, 0.03), (0.7, 0.6, 0.07), 0.82),
                    prim(PrimitiveKind::Ellipsoid, (-0.3, 0.8, 0.02), (0.5, 0.4, 0.06), 0.88),
                    prim(PrimitiveKind::Ellipsoid, (0.9, -0.7, 0.02), (0.45, 0.4, 0.06), 0.86),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(1),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Barn: base box + gable roof + big doors + 2 hay bales.
    registry
        .register(
            EntityKind::Barn,
            ObjectModel {
                key: "barn",
                name: "Barn".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Box, (0.0, 0.0, 0.0), (4.0, 3.0, 2.6), 0.5),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 2.6), (0.6, 2.4, 4.0), 0.55),
                    prim(PrimitiveKind::Box, (0.0, -1.55, 0.9), (1.4, 0.15, 1.8), 0.45),
                    prim(PrimitiveKind::Box, (1.0, -1.55, 0.7), (0.7, 0.12, 1.4), 0.4),
                    prim(PrimitiveKind::Cylinder, (-1.4, 1.0, 0.45), (0.45, 0.45, 0.9), 0.75),
                    prim(PrimitiveKind::Cylinder, (-1.4, 0.0, 0.45), (0.45, 0.45, 0.9), 0.7),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(15),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Player: torso + hat crown + hat brim + 2 legs + arm.
    registry
        .register(
            EntityKind::Player,
            ObjectModel {
                key: "player",
                name: "Player".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Box, (0.0, 0.0, 1.0), (1.0, 0.8, 1.4), 0.9),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 1.9), (0.75, 0.75, 0.25), 0.6),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 1.75), (1.05, 1.05, 0.1), 0.6),
                    prim(PrimitiveKind::Capsule, (-0.3, 0.0, 0.0), (0.22, 0.22, 1.0), 0.8),
                    prim(PrimitiveKind::Capsule, (0.3, 0.0, 0.0), (0.22, 0.22, 1.0), 0.8),
                    prim(PrimitiveKind::Capsule, (0.65, 0.0, 1.1), (0.18, 0.18, 1.0), 0.85),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(20),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Sheriff: torso + hat + brim + star badge + 2 legs (distinct albedo).
    registry
        .register(
            EntityKind::Sheriff,
            ObjectModel {
                key: "sheriff",
                name: "Sheriff".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Box, (0.0, 0.0, 1.0), (1.1, 0.8, 1.4), 0.7),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 1.9), (0.78, 0.78, 0.28), 0.8),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 1.74), (1.1, 1.1, 0.1), 0.8),
                    prim(PrimitiveKind::Ellipsoid, (0.3, -0.42, 1.5), (0.2, 0.1, 0.2), 1.0),
                    prim(PrimitiveKind::Capsule, (-0.3, 0.0, 0.0), (0.22, 0.22, 1.0), 0.6),
                    prim(PrimitiveKind::Capsule, (0.3, 0.0, 0.0), (0.22, 0.22, 1.0), 0.6),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(20),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Deputy: slimmer torso + hat + 2 legs + rifle arm.
    registry
        .register(
            EntityKind::Deputy,
            ObjectModel {
                key: "deputy",
                name: "Deputy".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Box, (0.0, 0.0, 1.0), (0.95, 0.75, 1.35), 0.6),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 1.85), (0.7, 0.7, 0.24), 0.7),
                    prim(PrimitiveKind::Capsule, (-0.28, 0.0, 0.0), (0.2, 0.2, 1.0), 0.55),
                    prim(PrimitiveKind::Capsule, (0.28, 0.0, 0.0), (0.2, 0.2, 1.0), 0.55),
                    prim(PrimitiveKind::Box, (0.6, 0.0, 1.0), (0.9, 0.12, 0.12), 0.3),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(20),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Outlaw: dark duster + hat + 2 legs + bandana knot.
    registry
        .register(
            EntityKind::Outlaw,
            ObjectModel {
                key: "outlaw",
                name: "Outlaw".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Box, (0.0, 0.0, 1.0), (1.05, 0.8, 1.5), 0.35),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 1.95), (0.72, 0.72, 0.26), 0.3),
                    prim(PrimitiveKind::Ellipsoid, (0.0, -0.35, 1.55), (0.3, 0.12, 0.25), 0.8),
                    prim(PrimitiveKind::Capsule, (-0.28, 0.0, 0.0), (0.2, 0.2, 1.0), 0.3),
                    prim(PrimitiveKind::Capsule, (0.28, 0.0, 0.0), (0.2, 0.2, 1.0), 0.3),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(20),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Loot: money bag + cinch + 2 coin stacks + clasp.
    registry
        .register(
            EntityKind::Loot,
            ObjectModel {
                key: "loot",
                name: "Loot".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 0.35), (0.7, 0.7, 0.7), 1.0),
                    prim(PrimitiveKind::Ellipsoid, (0.0, 0.0, 0.75), (0.55, 0.55, 0.35), 1.0),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 0.78), (0.3, 0.3, 0.12), 0.6),
                    prim(PrimitiveKind::Cylinder, (0.55, 0.35, 0.1), (0.18, 0.18, 0.2), 0.95),
                    prim(PrimitiveKind::Cylinder, (-0.5, -0.3, 0.08), (0.16, 0.16, 0.16), 0.95),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(5),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Horse: body capsule + neck + head + 4 legs.
    registry
        .register(
            EntityKind::Horse,
            ObjectModel {
                key: "horse",
                name: "Horse".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Capsule, (0.0, 0.0, 1.1), (0.55, 0.9, 0.55), 0.55),
                    prim(PrimitiveKind::Box, (0.0, 0.85, 1.5), (0.3, 0.7, 0.9), 0.5),
                    prim(PrimitiveKind::Box, (0.0, 1.25, 1.85), (0.26, 0.5, 0.35), 0.5),
                    prim(PrimitiveKind::Capsule, (-0.35, -0.6, 0.0), (0.13, 0.13, 1.0), 0.5),
                    prim(PrimitiveKind::Capsule, (0.35, -0.6, 0.0), (0.13, 0.13, 1.0), 0.5),
                    prim(PrimitiveKind::Capsule, (-0.35, 0.6, 0.0), (0.13, 0.13, 1.0), 0.5),
                    prim(PrimitiveKind::Capsule, (0.35, 0.6, 0.0), (0.13, 0.13, 1.0), 0.5),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(15),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // House: walls + gable roof + chimney + door + window.
    registry
        .register(
            EntityKind::House,
            ObjectModel {
                key: "house",
                name: "House".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Box, (0.0, 0.0, 0.0), (3.0, 3.0, 2.4), 0.6),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 2.4), (0.5, 2.1, 3.0), 0.5),
                    prim(PrimitiveKind::Box, (0.9, 0.9, 2.6), (0.4, 0.4, 1.2), 0.45),
                    prim(PrimitiveKind::Box, (0.0, -1.53, 0.75), (0.8, 0.12, 1.5), 0.4),
                    prim(PrimitiveKind::Box, (-0.9, -1.53, 1.6), (0.7, 0.1, 0.6), 0.9),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(25),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Saloon: false-front box + roof + 2 porch posts + sign board + doors.
    registry
        .register(
            EntityKind::Saloon,
            ObjectModel {
                key: "saloon",
                name: "Saloon".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Box, (0.0, 0.0, 0.0), (4.0, 3.0, 2.8), 0.55),
                    prim(PrimitiveKind::Box, (0.0, -1.7, 2.9), (4.0, 0.3, 1.2), 0.5),
                    prim(PrimitiveKind::Cylinder, (-1.6, -1.6, 0.0), (0.14, 0.14, 2.6), 0.45),
                    prim(PrimitiveKind::Cylinder, (1.6, -1.6, 0.0), (0.14, 0.14, 2.6), 0.45),
                    prim(PrimitiveKind::Box, (0.0, -1.62, 2.2), (1.6, 0.1, 0.6), 0.85),
                    prim(PrimitiveKind::Box, (0.0, -1.55, 1.0), (1.2, 0.12, 2.0), 0.4),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(25),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Sheriff office: blockhouse + roof + 2 posts + star sign + barred door.
    registry
        .register(
            EntityKind::SheriffOffice,
            ObjectModel {
                key: "sheriff_office",
                name: "Sheriff Office".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Box, (0.0, 0.0, 0.0), (3.2, 3.4, 2.6), 0.55),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 2.6), (0.4, 2.2, 3.2), 0.5),
                    prim(PrimitiveKind::Box, (0.0, -1.8, 2.75), (2.0, 0.1, 0.5), 0.9),
                    prim(PrimitiveKind::Ellipsoid, (0.0, -1.8, 2.75), (0.35, 0.12, 0.35), 1.0),
                    prim(PrimitiveKind::Box, (0.0, -1.72, 0.9), (0.9, 0.1, 1.8), 0.35),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(25),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Sign: post + board + 2 nails + diagonal brace.
    registry
        .register(
            EntityKind::Sign,
            ObjectModel {
                key: "sign",
                name: "Sign".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 0.0), (0.12, 0.12, 2.0), 0.45),
                    prim(PrimitiveKind::Box, (0.0, 0.0, 1.7), (1.6, 0.12, 0.8), 0.7),
                    prim(PrimitiveKind::Ellipsoid, (-0.55, -0.07, 1.85), (0.07, 0.07, 0.07), 0.9),
                    prim(PrimitiveKind::Ellipsoid, (0.55, -0.07, 1.85), (0.07, 0.07, 0.07), 0.9),
                    prim(PrimitiveKind::Box, (0.35, 0.0, 0.9), (0.1, 0.1, 1.1), 0.4),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(5),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Fence: 2 posts + 2 rails + diagonal brace.
    registry
        .register(
            EntityKind::Fence,
            ObjectModel {
                key: "fence",
                name: "Fence".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Cylinder, (-0.9, 0.0, 0.0), (0.09, 0.09, 1.2), 0.5),
                    prim(PrimitiveKind::Cylinder, (0.9, 0.0, 0.0), (0.09, 0.09, 1.2), 0.5),
                    prim(PrimitiveKind::Box, (0.0, 0.0, 1.05), (2.0, 0.08, 0.14), 0.55),
                    prim(PrimitiveKind::Box, (0.0, 0.0, 0.65), (2.0, 0.08, 0.14), 0.55),
                    prim(PrimitiveKind::Box, (0.0, 0.0, 0.85), (0.1, 0.08, 0.9), 0.45),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(5),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Barrel: stave body + 2 hoops + lid + bung.
    registry
        .register(
            EntityKind::Barrel,
            ObjectModel {
                key: "barrel",
                name: "Barrel".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 0.0), (0.5, 0.5, 1.1), 0.6),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 0.25), (0.54, 0.54, 0.08), 0.35),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 0.85), (0.54, 0.54, 0.08), 0.35),
                    prim(PrimitiveKind::Ellipsoid, (0.0, 0.0, 1.12), (0.5, 0.5, 0.08), 0.65),
                    prim(PrimitiveKind::Cylinder, (0.25, 0.25, 1.16), (0.08, 0.08, 0.06), 0.4),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(5),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Crate: box + 4 edge planks.
    registry
        .register(
            EntityKind::Crate,
            ObjectModel {
                key: "crate",
                name: "Crate".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Box, (0.0, 0.0, 0.0), (1.0, 1.0, 1.0), 0.65),
                    prim(PrimitiveKind::Box, (0.0, -0.52, 0.0), (1.04, 0.06, 1.04), 0.55),
                    prim(PrimitiveKind::Box, (0.0, 0.52, 0.0), (1.04, 0.06, 1.04), 0.55),
                    prim(PrimitiveKind::Box, (-0.52, 0.0, 0.0), (0.06, 1.04, 1.04), 0.55),
                    prim(PrimitiveKind::Box, (0.52, 0.0, 0.0), (0.06, 1.04, 1.04), 0.55),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(5),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Well: stone ring + 2 posts + roof + bucket.
    registry
        .register(
            EntityKind::Well,
            ObjectModel {
                key: "well",
                name: "Well".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 0.0), (0.8, 0.8, 0.7), 0.5),
                    prim(PrimitiveKind::Cylinder, (0.0, 0.0, 0.72), (0.55, 0.55, 0.1), 0.25),
                    prim(PrimitiveKind::Cylinder, (-0.7, 0.0, 0.0), (0.08, 0.08, 1.6), 0.45),
                    prim(PrimitiveKind::Cylinder, (0.7, 0.0, 0.0), (0.08, 0.08, 1.6), 0.45),
                    prim(PrimitiveKind::Box, (0.0, 0.0, 1.7), (1.9, 1.0, 0.12), 0.5),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(5),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // Cow: body + head + 2 horns + 4 legs (muzzle as 8th for distinct snout).
    registry
        .register(
            EntityKind::Cow,
            ObjectModel {
                key: "cow",
                name: "Cow".to_string(),
                primitives: vec![
                    prim(PrimitiveKind::Ellipsoid, (0.0, 0.0, 0.85), (0.6, 1.0, 0.55), 0.85),
                    prim(PrimitiveKind::Box, (0.0, 0.95, 1.1), (0.35, 0.45, 0.4), 0.85),
                    prim(PrimitiveKind::Cone, (-0.16, 0.95, 1.35), (0.08, 0.08, 0.25), 0.7),
                    prim(PrimitiveKind::Cone, (0.16, 0.95, 1.35), (0.08, 0.08, 0.25), 0.7),
                    prim(PrimitiveKind::Capsule, (-0.28, -0.55, 0.0), (0.11, 0.11, 0.75), 0.7),
                    prim(PrimitiveKind::Capsule, (0.28, -0.55, 0.0), (0.11, 0.11, 0.75), 0.7),
                    prim(PrimitiveKind::Capsule, (-0.28, 0.55, 0.0), (0.11, 0.11, 0.75), 0.7),
                    prim(PrimitiveKind::Capsule, (0.28, 0.55, 0.0), (0.11, 0.11, 0.75), 0.7),
                ],
                bounding_box: BoundingBox::default(),
                draw_key: DrawKey(8),
                animations: HashMap::new(),
            },
        )
        .unwrap();

    // --- T-302: populate Walk and Idle animations per entity kind ---
    // Walk: 4-frame Loop cycle for player-class entities.
    // Idle: 2-4 frame PingPong for all 21 kinds.

    let walk4 = walk_animation();
    let idle4 = idle_animation_pingpong(4);
    let idle2 = idle_animation_pingpong(2);

    // Player-class: Walk + Idle
    for kind in [
        EntityKind::Player,
        EntityKind::Sheriff,
        EntityKind::Deputy,
        EntityKind::Outlaw,
        EntityKind::Horse,
    ] {
        let mut anims = HashMap::new();
        anims.insert(AnimKey::Walk, walk4.clone());
        anims.insert(AnimKey::Idle, idle4.clone());
        registry.set_animations(kind, anims).unwrap();
    }

    // All other kinds: Idle only (PingPong)
    for kind in [
        EntityKind::Tree,
        EntityKind::Shrub,
        EntityKind::Cactus,
        EntityKind::Rock,
        EntityKind::Water,
        EntityKind::Barn,
        EntityKind::Loot,
        EntityKind::House,
        EntityKind::Saloon,
        EntityKind::SheriffOffice,
        EntityKind::Sign,
        EntityKind::Fence,
        EntityKind::Barrel,
        EntityKind::Crate,
        EntityKind::Well,
        EntityKind::Cow,
    ] {
        let mut anims = HashMap::new();
        anims.insert(AnimKey::Idle, idle2.clone());
        registry.set_animations(kind, anims).unwrap();
    }

    registry
}

/// T-302: 4-frame walk cycle (Loop mode).
/// Frame deltas shift each primitive slightly side-to-side to suggest leg movement.
fn walk_animation() -> Animation {
    let mut frames = Vec::new();
    for i in 0..4 {
        let mut deltas = Vec::new();
        // Per-primitive deltas indexed by primitive order
        for _prim_idx in 0..8 {
            let sway = match i {
                0 => (0.0, 0.0, 0.0),
                1 => (0.1, 0.05, 0.0),
                2 => (0.0, 0.1, 0.0),
                3 => (-0.1, 0.05, 0.0),
                _ => (0.0, 0.0, 0.0),
            };
            deltas.push(PrimitiveDelta {
                translation: sway,
                rotation: (0.0, 0.0, 0.0),
                scale: (1.0, 1.0, 1.0),
            });
        }
        frames.push(AnimFrame { primitive_deltas: deltas });
    }
    Animation {
        frames,
        frame_duration: 2, // 2 turns per frame (~150ms at 7.5 turns/sec)
        loop_mode: LoopMode::Loop,
    }
}

/// T-302: idle animation (PingPong mode) with `n` frames.
/// Gentle breathing sway: primitives move slightly up/down and back.
fn idle_animation_pingpong(n: usize) -> Animation {
    let mut frames = Vec::new();
    for i in 0..n {
        let mut deltas = Vec::new();
        for _prim_idx in 0..8 {
            let lift = if i % 2 == 0 { 0.05 } else { -0.05 };
            deltas.push(PrimitiveDelta {
                translation: (0.0, lift, 0.0),
                rotation: (0.0, 0.0, 0.0),
                scale: (1.0, 1.0, 1.0),
            });
        }
        frames.push(AnimFrame { primitive_deltas: deltas });
    }
    Animation {
        frames,
        frame_duration: 5, // 5 turns per frame (~500ms at 7.5 turns/sec)
        loop_mode: LoopMode::PingPong,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_returns_placeholder_for_unknown_kind() {
        let reg = ModelRegistry::new();
        let model = reg.model_for(EntityKind::Tree); // Not registered
        assert_eq!(model.key, "placeholder");
        assert_eq!(model.primitives.len(), 0);
    }

    #[test]
    fn registry_deterministic_lookup() {
        let mut reg = ModelRegistry::new();
        let model = ObjectModel {
            key: "test_model",
            name: "Test".to_string(),
            primitives: vec![],
            bounding_box: BoundingBox::default(),
            draw_key: DrawKey(0),
            animations: HashMap::new(),
        };
        reg.register(EntityKind::Player, model).unwrap();

        let m1 = reg.model_for(EntityKind::Player);
        let m2 = reg.model_for(EntityKind::Player);
        assert_eq!(m1.key, m2.key);
        assert_eq!(m1.key, "test_model");
    }

    #[test]
    fn registry_registration() {
        let mut reg = ModelRegistry::new();
        let model = ObjectModel {
            key: "tree_oak",
            name: "Oak Tree".to_string(),
            primitives: vec![],
            bounding_box: BoundingBox::default(),
            draw_key: DrawKey(10),
            animations: HashMap::new(),
        };
        assert!(reg.register(EntityKind::Tree, model.clone()).is_ok());
        assert!(reg.register(EntityKind::Tree, model.clone()).is_err()); // duplicate
    }

    /// T-301: the v2.1.0 content set fixes the roster at 21 entity kinds.
    #[test]
    fn entity_kind_set_has_twenty_one_kinds() {
        assert_eq!(
            EntityKind::all().len(),
            21,
            "v2.1.0 content set: 21 entity kinds expected"
        );
    }

    /// T-301: every entity kind in `all()` must be distinct (no duplicates).
    #[test]
    fn entity_kind_all_list_has_no_duplicates() {
        let all = EntityKind::all();
        let mut seen = std::collections::HashSet::new();
        for kind in all {
            assert!(seen.insert(*kind), "duplicate EntityKind in all(): {kind:?}");
        }
    }

    /// T-301: every model in the standard registry rasterises to a non-empty
    /// sprite (headless smoke test of the full content set).
    #[test]
    fn every_standard_model_rasterises_to_nonempty_sprite() {
        let registry = standard_registry();
        let camera = crate::render::Camera::fixed_isometric();
        let raster = crate::render::Rasteriser::new(80, 50);
        for kind in EntityKind::all() {
            let model = registry.model_for(*kind);
            assert_ne!(
                model.key, "placeholder",
                "entity kind {kind:?} has no registered model"
            );
            let sprite = raster.render(model, &camera, None);
            assert!(
                !sprite.cells.is_empty() && sprite.width > 0 && sprite.height > 0,
                "model {} rasterised to an empty sprite",
                model.key
            );
        }
    }

    /// T-301: standard_registry registers exactly the 21 kinds with >= 5
    /// primitives each (complements the game.rs-side assertions).
    #[test]
    fn standard_registry_is_complete() {
        let registry = standard_registry();
        let all = EntityKind::all();
        assert_eq!(all.len(), 21);
        for kind in all {
            assert!(registry.contains(*kind), "{kind:?} not registered");
            let model = registry.model_for(*kind);
            assert!(
                model.primitives.len() >= 5,
                "model for {kind:?} has only {} primitives",
                model.primitives.len()
            );
        }
    }
}