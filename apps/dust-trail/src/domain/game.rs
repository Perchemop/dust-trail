match Self::prop_tile_entity_kind(tile) {
                    Some(kind) => prop_tiles.push((kind, x, y)),
                    None => {
                        let sprite = tile.to_sprite(&camera);
                        tile_sprites.push((sprite, x, y));
                    }
                }