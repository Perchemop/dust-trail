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

    #[derive(Hash)]
}
impl TileType {
    /// The glyph used to render this tile.
    pub fn glyph(self) -> char {