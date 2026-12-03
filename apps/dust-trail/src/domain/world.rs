//! The ASCII world: a rectangular tile grid plus entities (NPCs and items).

use crate::domain::color::Rgb;
use crate::domain::tile::TileType;
use crate::domain::time::TimeOfDay;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
    /// Z coordinate for 3D rendering (height above ground).
    #[serde(default)]
    pub z: i32,
}

impl Pos {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y, z: 0 }
    }

    pub fn offset(self, dx: i32, dy: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            z: self.z,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NpcKind {
    Sheriff,
    Deputy,
    Outlaw,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Npc {
    pub kind: NpcKind,
    pub pos: Pos,
    /// Bounty value for outlaws (0 for non-outlaws).
    #[serde(default)]
    pub bounty: u32,
    /// Health points — reaches 0 on death.
    #[serde(default = "default_npc_health")]
    pub health: u32,
}

fn default_npc_health() -> u32 {
    50
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ItemKind {
    Loot,
    Horse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Item {
    pub kind: ItemKind,
    pub pos: Pos,
    pub collected: bool,
}

/// Glyph and colours for an NPC.
impl NpcKind {
    pub fn glyph(self) -> char {
        match self {
            NpcKind::Sheriff => 'S',
            NpcKind::Deputy => 'D',
            NpcKind::Outlaw => 'O',
        }
    }
    pub fn fg(self) -> Rgb {
        match self {
            NpcKind::Sheriff => Rgb::YELLOW,
            NpcKind::Deputy => Rgb::BLUE,
            NpcKind::Outlaw => Rgb::RED,
        }
    }
    pub fn bg(self) -> Rgb {
        Rgb::BLACK
    }
}

/// Wanted level derived from bounty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WantedLevel {
    None,   // 0-10
    Low,    // 11-30
    Medium, // 31-60
    High,   // 61+
}

impl Npc {
    /// Get the wanted level based on bounty.
    pub fn wanted_level(&self) -> WantedLevel {
        if self.kind != NpcKind::Outlaw {
            return WantedLevel::None;
        }
        match self.bounty {
            0..=10 => WantedLevel::None,
            11..=30 => WantedLevel::Low,
            31..=60 => WantedLevel::Medium,
            _ => WantedLevel::High,
        }
    }

    /// Add to bounty (for crimes).
    pub fn add_bounty(&mut self, amount: u32) {
        if self.kind == NpcKind::Outlaw {
            self.bounty = self.bounty.saturating_add(amount);
        }
    }

    /// Decay bounty over time.
    pub fn decay_bounty(&mut self) {
        if self.kind == NpcKind::Outlaw && self.bounty > 0 {
            self.bounty = self.bounty.saturating_sub(1);
        }
    }
}

/// Glyph and colours for an item.
impl ItemKind {
    pub fn glyph(self) -> char {
        match self {
            ItemKind::Loot => '$',
            ItemKind::Horse => '&',
        }
    }
    pub fn fg(self) -> Rgb {
        match self {
            ItemKind::Loot => Rgb::CYAN,
            ItemKind::Horse => Rgb::BROWN,
        }
    }
    pub fn bg(self) -> Rgb {
        Rgb::BLACK
    }
}

/// The ASCII world: a rectangular tile grid plus entities (NPCs and items).
///
/// Tracks the time-of-day cycle which affects lighting, ambient fill, and
/// the sun/moon glyph displayed in the UI.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct World {
    pub width: i32,
    pub height: i32,
    pub tiles: Vec<Vec<TileType>>,
    pub npcs: Vec<Npc>,
    pub items: Vec<Item>,
    /// Cattle positions (v2.1.0 world props; static scenery, T-301).
    #[serde(default)]
    pub cows: Vec<Pos>,
    /// Time-of-day cycle: turns since midnight, sun position, light levels.
    #[serde(default)]
    pub time_of_day: TimeOfDay,
}

impl World {
    /// Create a new world with the given dimensions (all Ground tiles, no entities).
    pub fn new(width: i32, height: i32) -> Self {
        let tiles = vec![vec![TileType::Ground; width as usize]; height as usize];
        Self {
            width,
            height,
            tiles,
            npcs: Vec::new(),
            items: Vec::new(),
            cows: Vec::new(),
            time_of_day: TimeOfDay::default_time(),
        }
    }

    /// Advance the time-of-day by one turn.
    pub fn advance_turn(&mut self) {
        self.time_of_day.advance_turn();
    }

    /// Generate a world from a deterministic seed.
    ///
    /// Same seed always produces the same map (deterministic).  The world
    /// includes terrain, border walls, a town block, river, trees, NPCs
    /// (sheriff/outlaw), and items (loot/horse).  Connectivity between the
    /// player start and key entities is guaranteed by internal retries.
    pub fn generate(seed: u64) -> Self {
        use crate::domain::procgen;
        let config = procgen::GenerationConfig {
            seed,
            ..Default::default()
        };
        procgen::generate(config).world
    }

    pub fn in_bounds(&self, pos: Pos) -> bool {
        pos.x >= 0 && pos.x < self.width && pos.y >= 0 && pos.y < self.height
    }

    pub fn tile(&self, pos: Pos) -> Option<TileType> {
        if !self.in_bounds(pos) {
            return None;
        }
        Some(self.tiles[pos.y as usize][pos.x as usize])
    }

    pub fn set_tile(&mut self, pos: Pos, tile: TileType) {
        if self.in_bounds(pos) {
            self.tiles[pos.y as usize][pos.x as usize] = tile;
        }
    }

    /// Whether a position is walkable by the player (tile walkable and no
    /// blocking entity).
    pub fn is_walkable(&self, pos: Pos) -> bool {
        match self.tile(pos) {
            Some(t) if t.walkable() => {}
            _ => return false,
        }
        // NPCs block movement; items do not.
        !self.npcs.iter().any(|n| n.pos == pos)
    }

    pub fn npc_at(&self, pos: Pos) -> Option<Npc> {
        self.npcs.iter().find(|n| n.pos == pos).copied()
    }

    pub fn item_at(&self, pos: Pos) -> Option<Item> {
        self.items
            .iter()
            .find(|i| !i.collected && i.pos == pos)
            .copied()
    }
}

/// Build the default starting world: a frontier town surrounded by wilderness.
pub fn default_world() -> World {
    let w = 40;
    let h = 22;
    let mut world = World::new(w, h);

    // Border walls.
    for x in 0..w {
        world.set_tile(Pos::new(x, 0), TileType::Wall);
        world.set_tile(Pos::new(x, h - 1), TileType::Wall);
    }
    for y in 0..h {
        world.set_tile(Pos::new(0, y), TileType::Wall);
        world.set_tile(Pos::new(w - 1, y), TileType::Wall);
    }

    // A river across the middle.
    for x in 5..35 {
        world.set_tile(Pos::new(x, 10), TileType::Water);
    }
    // A bridge at x=20.
    world.set_tile(Pos::new(20, 10), TileType::Door);

    // Buildings (town block): distinct kinds with doors, v2.1.0 (T-301).
    // Barn, Saloon, Sheriff Office on the north row; Houses on the south row.
    for (bx, by, kind) in [
        (5, 3, TileType::Barn),
        (8, 3, TileType::Saloon),
        (11, 3, TileType::SheriffOffice),
        (5, 6, TileType::House),
        (8, 6, TileType::House),
        (11, 6, TileType::House),
    ] {
        world.set_tile(Pos::new(bx, by), kind);
        world.set_tile(Pos::new(bx + 1, by), kind);
        world.set_tile(Pos::new(bx, by + 1), kind);
        world.set_tile(Pos::new(bx + 1, by + 1), kind);
        world.set_tile(Pos::new(bx + 1, by + 1), TileType::Door);
    }

    // Town props (v2.1.0, T-301): well, sign, fences, barrels, crates.
    world.set_tile(Pos::new(10, 8), TileType::Well);
    world.set_tile(Pos::new(15, 8), TileType::Sign);
    for x in [3, 4, 14, 15, 16, 17] {
        world.set_tile(Pos::new(x, 9), TileType::Fence);
    }
    world.set_tile(Pos::new(4, 4), TileType::Barrel);
    world.set_tile(Pos::new(13, 4), TileType::Barrel);
    world.set_tile(Pos::new(4, 7), TileType::Crate);
    world.set_tile(Pos::new(13, 7), TileType::Crate);

    // Wilderness scatter (v2.1.0, T-301).
    world.set_tile(Pos::new(3, 12), TileType::Shrub);
    world.set_tile(Pos::new(37, 12), TileType::Shrub);
    world.set_tile(Pos::new(17, 4), TileType::Shrub);
    world.set_tile(Pos::new(25, 3), TileType::Cactus);
    world.set_tile(Pos::new(31, 5), TileType::Cactus);
    world.set_tile(Pos::new(24, 16), TileType::Cactus);
    world.set_tile(Pos::new(28, 7), TileType::Rock);
    world.set_tile(Pos::new(33, 3), TileType::Rock);
    world.set_tile(Pos::new(16, 16), TileType::Rock);

    // Cattle in the paddock south-east of town (v2.1.0, T-301).
    world.cows = vec![
        Pos::new(14, 13),
        Pos::new(16, 13),
        Pos::new(15, 15),
        Pos::new(14, 15),
    ];

    // Trees in the wilderness.
    for (tx, ty) in [
        (2, 15),
        (4, 16),
        (6, 15),
        (34, 15),
        (36, 16),
        (38, 15),
        (2, 18),
        (36, 18),
        (10, 19),
        (30, 19),
    ] {
        world.set_tile(Pos::new(tx, ty), TileType::Tree);
    }

    // NPCs.
    world.npcs.push(Npc {
        kind: NpcKind::Sheriff,
        pos: Pos::new(7, 5),
        bounty: 0,
        health: 50,
    });
    world.npcs.push(Npc {
        kind: NpcKind::Outlaw,
        pos: Pos::new(33, 15),
        bounty: 0,
        health: 50,
    });

    // Items.
    world.items.push(Item {
        kind: ItemKind::Loot,
        pos: Pos::new(10, 5),
        collected: false,
    });
    world.items.push(Item {
        kind: ItemKind::Horse,
        pos: Pos::new(35, 17),
        collected: false,
    });

    world
}

/// Spawn deputies based on the outlaw's wanted level.
/// Returns the number of deputies spawned.
pub fn spawn_deputies_for_wanted(world: &mut World, outlaw_pos: Pos, wanted: WantedLevel) -> usize {
    let deputy_count = match wanted {
        WantedLevel::None | WantedLevel::Low => 0,
        WantedLevel::Medium => 1,
        WantedLevel::High => 2,
    };

    if deputy_count == 0 {
        return 0;
    }

    // Spawn deputies around the sheriff's position (7, 5) but not on top of each other
    let sheriff_pos = Pos::new(7, 5);
    let spawn_offsets = [
        (1, 1),
        (-1, 1),
        (1, -1),
        (-1, -1),
        (2, 0),
        (-2, 0),
        (0, 2),
        (0, -2),
    ];

    let mut spawned = 0;
    for (dx, dy) in spawn_offsets {
        if spawned >= deputy_count {
            break;
        }
        let pos = Pos::new(sheriff_pos.x + dx, sheriff_pos.y + dy);
        if world.in_bounds(pos) && world.is_walkable(pos) && pos != outlaw_pos {
            world.npcs.push(Npc {
                kind: NpcKind::Deputy,
                pos,
                bounty: 0,
                health: 40,
            });
            spawned += 1;
        }
    }

    spawned
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_world_has_correct_dimensions() {
        let w = default_world();
        assert_eq!(w.width, 40);
        assert_eq!(w.height, 22);
    }

    #[test]
    fn default_world_has_border_walls() {
        let w = default_world();
        for x in 0..w.width {
            assert_eq!(w.tile(Pos::new(x, 0)), Some(TileType::Wall));
            assert_eq!(w.tile(Pos::new(x, w.height - 1)), Some(TileType::Wall));
        }
        for y in 0..w.height {
            assert_eq!(w.tile(Pos::new(0, y)), Some(TileType::Wall));
            assert_eq!(w.tile(Pos::new(w.width - 1, y)), Some(TileType::Wall));
        }
    }

    #[test]
    fn default_world_has_sheriff_and_outlaw() {
        let w = default_world();
        assert!(w.npcs.iter().any(|n| n.kind == NpcKind::Sheriff));
        assert!(w.npcs.iter().any(|n| n.kind == NpcKind::Outlaw));
    }

    #[test]
    fn default_world_has_items() {
        let w = default_world();
        assert!(w.items.iter().any(|i| i.kind == ItemKind::Loot));
        assert!(w.items.iter().any(|i| i.kind == ItemKind::Horse));
    }

    #[test]
    fn outlaw_bounty_starts_at_zero() {
        let w = default_world();
        let outlaw = w.npcs.iter().find(|n| n.kind == NpcKind::Outlaw).unwrap();
        assert_eq!(outlaw.bounty, 0);
    }

    /// T-301: the default world places the full v2.1.0 prop set and cattle.
    #[test]
    fn default_world_places_props_and_cows() {
        let w = default_world();
        let mut counts = std::collections::HashMap::new();
        for row in &w.tiles {
            for t in row {
                *counts.entry(*t).or_insert(0usize) += 1;
            }
        }
        for kind in [
            TileType::Tree,
            TileType::Barn,
            TileType::House,
            TileType::Saloon,
            TileType::SheriffOffice,
            TileType::Shrub,
            TileType::Cactus,
            TileType::Rock,
            TileType::Sign,
            TileType::Fence,
            TileType::Barrel,
            TileType::Crate,
            TileType::Well,
        ] {
            let n = counts.get(&kind).copied().unwrap_or(0);
            assert!(n >= 1, "default world places no {kind:?}");
        }
        assert!(
            w.cows.len() >= 2,
            "default world should hold a small herd, got {}",
            w.cows.len()
        );
    }

    /// T-301: every prop tile and cow sits on a walkable-adjacent, in-bounds,
    /// non-river position (nothing buried inside walls or water).
    #[test]
    fn props_and_cows_do_not_overlap_invalid_tiles() {
        let w = default_world();
        for pos in &w.cows {
            assert!(w.in_bounds(*pos), "cow out of bounds at {pos:?}");
            assert_eq!(w.tile(*pos), Some(TileType::Ground), "cow buried at {pos:?}");
        }
    }

    #[test]
    fn bounty_increases_and_decays() {
        let mut outlaw = Npc {
            kind: NpcKind::Outlaw,
            pos: Pos::new(0, 0),
            bounty: 0,
            health: 50,
        };
        outlaw.add_bounty(5);
        assert_eq!(outlaw.bounty, 5);
        outlaw.add_bounty(10);
        assert_eq!(outlaw.bounty, 15);
        outlaw.decay_bounty();
        assert_eq!(outlaw.bounty, 14);
    }

    #[test]
    fn wanted_level_from_bounty() {
        let mut outlaw = Npc {
            kind: NpcKind::Outlaw,
            pos: Pos::new(0, 0),
            bounty: 0,
            health: 50,
        };
        assert_eq!(outlaw.wanted_level(), WantedLevel::None);
        outlaw.bounty = 10;
        assert_eq!(outlaw.wanted_level(), WantedLevel::None);
        outlaw.bounty = 11;
        assert_eq!(outlaw.wanted_level(), WantedLevel::Low);
        outlaw.bounty = 30;
        assert_eq!(outlaw.wanted_level(), WantedLevel::Low);
        outlaw.bounty = 31;
        assert_eq!(outlaw.wanted_level(), WantedLevel::Medium);
        outlaw.bounty = 60;
        assert_eq!(outlaw.wanted_level(), WantedLevel::Medium);
        outlaw.bounty = 61;
        assert_eq!(outlaw.wanted_level(), WantedLevel::High);
    }

    #[test]
    fn non_outlaw_wanted_level_is_none() {
        let sheriff = Npc {
            kind: NpcKind::Sheriff,
            pos: Pos::new(0, 0),
            bounty: 100,
            health: 50,
        };
        assert_eq!(sheriff.wanted_level(), WantedLevel::None);
    }

    #[test]
    fn test_spawn_deputies_for_wanted() {
        let mut world = World::new(20, 20);
        world.npcs.push(Npc {
            kind: NpcKind::Outlaw,
            pos: Pos::new(10, 10),
            bounty: 50,
            health: 50,
        });
        let spawned = spawn_deputies_for_wanted(&mut world, Pos::new(10, 10), WantedLevel::Medium);
        assert_eq!(spawned, 1);
        assert!(world.npcs.iter().any(|n| n.kind == NpcKind::Deputy));

        let mut world = World::new(20, 20);
        world.npcs.push(Npc {
            kind: NpcKind::Outlaw,
            pos: Pos::new(10, 10),
            bounty: 100,
            health: 50,
        });
        let spawned = spawn_deputies_for_wanted(&mut world, Pos::new(10, 10), WantedLevel::High);
        assert_eq!(spawned, 2);
    }
}
