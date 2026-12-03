//! Tile types for the ASCII world. Each tile has a glyph and default colours.
//! The palette is original; nothing is copied from a commercial product.
//!
//! T-301: prop/terrain-object tiles (Tree, buildings, props) render as 3D
//! models through the sprite path in the GUI; `glyph()`/`fg()`/`bg()` remain
//! the text-mode fallback. `Water` is a flat terrain tile by design.

use crate::domain::color::Rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TileType {
    Ground,
    Wall,
    /// Flat terrain surface (river). Documented out of the 3D sprite path.
    Water,
    Tree,
    /// Legacy generic building tile (pre-v2.1.0 saves). Renders as a House.
    /// New worlds place specific building tiles below.
    Building,
    Door,
    /// Specific building kinds (v2.1.0): distinct 3D models.
    Barn,
    House,
    Saloon,
    SheriffOffice,
    /// World props (v2.1.0).
    Shrub,
    Cactus,
    Rock,
    Sign,
    Fence,
    Barrel,
    Crate,
    Well,
    Loot,
    Horse,
}

impl TileType {
    /// The glyph used to render this tile.
    pub fn glyph(self) -> char {
        match self {
            TileType::Ground => '.',
            TileType::Wall => '#',
            TileType::Water => '~',
            TileType::Tree => 'T',
            TileType::Building => 'B',
            TileType::Door => '+',
            TileType::Barn => 'N',
            TileType::House => 'H',
            TileType::Saloon => 'S',
            TileType::SheriffOffice => 'O',
            TileType::Shrub => 'w',
            TileType::Cactus => 'Y',
            TileType::Rock => 'r',
            TileType::Sign => '!',
            TileType::Fence => 'x',
            TileType::Barrel => 'o',
            TileType::Crate => 'c',
            TileType::Well => 'U',
            TileType::Loot => '$',
            TileType::Horse => '&',
        }
    }

    /// Default foreground colour.
    pub fn fg(self) -> Rgb {
        match self {
            TileType::Ground => Rgb::GRAY,
            TileType::Wall => Rgb::DARK_GRAY,
            TileType::Water => Rgb::BLUE,
            TileType::Tree => Rgb::GREEN,
            TileType::Building | TileType::Barn | TileType::House => Rgb::BROWN,
            TileType::Door => Rgb::ORANGE,
            TileType::Saloon => Rgb::new(180, 120, 60),
            TileType::SheriffOffice => Rgb::new(140, 140, 160),
            TileType::Shrub => Rgb::new(90, 130, 70),
            TileType::Cactus => Rgb::new(70, 140, 80),
            TileType::Rock => Rgb::new(120, 120, 120),
            TileType::Sign => Rgb::new(200, 180, 120),
            TileType::Fence => Rgb::new(140, 100, 60),
            TileType::Barrel => Rgb::new(150, 110, 70),
            TileType::Crate => Rgb::new(170, 130, 80),
            TileType::Well => Rgb::new(110, 110, 110),
            TileType::Loot => Rgb::CYAN,
            TileType::Horse => Rgb::BROWN,
        }
    }

    /// Default background colour.
    pub fn bg(self) -> Rgb {
        match self {
            TileType::Water => Rgb::new(30, 60, 100),
            _ => Rgb::BLACK,
        }
    }

    /// Whether the player can walk onto this tile. World props are solid
    /// obstacles (T-301): only terrain-surface tiles and markers are walkable.
    pub fn walkable(self) -> bool {
        matches!(
            self,
            TileType::Ground
                | TileType::Door
                | TileType::Loot
                | TileType::Horse
        )
    }

    /// Create a flat sprite for this tile (gui feature only). Only flat
    /// terrain tiles reach this in the GUI path; prop tiles render as 3D
    /// models instead (T-301). The glyph fallback stays for text mode.
    #[cfg(feature = "gui")]
    pub fn to_sprite(&self, _camera: &crate::render::Camera) -> crate::render::Sprite {
        use crate::domain::color::Rgb;
        use crate::render::Sprite;

        let (ch, fg, bg) = match self {
            TileType::Ground => ('.', Rgb::GRAY, Rgb::BLACK),
            TileType::Wall => ('#', Rgb::DARK_GRAY, Rgb::BLACK),
            TileType::Water => ('~', Rgb::BLUE, Rgb::new(30, 60, 100)),
            TileType::Tree => ('T', Rgb::GREEN, Rgb::BLACK),
            TileType::Building => ('B', Rgb::BROWN, Rgb::BLACK),
            TileType::Door => ('+', Rgb::ORANGE, Rgb::BLACK),
            TileType::Barn => ('N', Rgb::BROWN, Rgb::BLACK),
            TileType::House => ('H', Rgb::BROWN, Rgb::BLACK),
            TileType::Saloon => ('S', Rgb::new(180, 120, 60), Rgb::BLACK),
            TileType::SheriffOffice => ('O', Rgb::new(140, 140, 160), Rgb::BLACK),
            TileType::Shrub => ('w', Rgb::new(90, 130, 70), Rgb::BLACK),
            TileType::Cactus => ('Y', Rgb::new(70, 140, 80), Rgb::BLACK),
            TileType::Rock => ('r', Rgb::new(120, 120, 120), Rgb::BLACK),
            TileType::Sign => ('!', Rgb::new(200, 180, 120), Rgb::BLACK),
            TileType::Fence => ('x', Rgb::new(140, 100, 60), Rgb::BLACK),
            TileType::Barrel => ('o', Rgb::new(150, 110, 70), Rgb::BLACK),
            TileType::Crate => ('c', Rgb::new(170, 130, 80), Rgb::BLACK),
            TileType::Well => ('U', Rgb::new(110, 110, 110), Rgb::BLACK),
            TileType::Loot => ('$', Rgb::CYAN, Rgb::BLACK),
            TileType::Horse => ('&', Rgb::BROWN, Rgb::BLACK),
        };

        Sprite {
            key: "tile",
            width: 1,
            height: 1,
            cells: vec![vec![(ch, fg, bg)]],
            depth: vec![vec![0.0]],
            anchor: (0, 0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T-301: world props are solid obstacles.
    #[test]
    fn world_props_are_not_walkable() {
        for tile in [
            TileType::Tree,
            TileType::Building,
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
            assert!(!tile.walkable(), "{tile:?} must block movement");
        }
        // Terrain surface + markers stay walkable.
        assert!(TileType::Ground.walkable());
        assert!(TileType::Door.walkable());
        assert!(TileType::Loot.walkable());
        assert!(TileType::Horse.walkable());
    }

    /// T-301: every tile kind has a distinct text-mode glyph (no collisions).
    #[test]
    fn tile_glyphs_are_unique() {
        let all = [
            TileType::Ground,
            TileType::Wall,
            TileType::Water,
            TileType::Tree,
            TileType::Building,
            TileType::Door,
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
            TileType::Loot,
            TileType::Horse,
        ];
        let mut seen = std::collections::HashSet::new();
        for t in all {
            assert!(seen.insert(t.glyph()), "duplicate glyph for {t:?}");
        }
    }

    /// T-301: old saves with the legacy `Building` tile still deserialize
    /// (save compatibility — the variant is retained).
    #[test]
    fn legacy_building_tile_survives_serde_roundtrip() {
        let tile: TileType = serde_json::from_str("\"Building\"").unwrap();
        assert_eq!(tile, TileType::Building);
        let round: TileType =
            serde_json::from_str(&serde_json::to_string(&TileType::SheriffOffice).unwrap())
                .unwrap();
        assert_eq!(round, TileType::SheriffOffice);
    }
}
