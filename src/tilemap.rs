use bevy::prelude::*;
use bevy::sprite::{Anchor, SpriteSheetBundle, TextureAtlas, TextureAtlasLayout};
use rand::prelude::*;
use std::ops::RangeInclusive;

const TILE_WIDTH: f32 = 256.0;
const TILE_HEIGHT: f32 = 128.0;
const ATLAS_COLUMNS: usize = 6;
const ATLAS_ROWS: usize = 3;
const GRASS_TILE_INDEX: usize = 0;
const WATER_TILE_INDEX: usize = 0;

#[derive(Clone, Resource)]
pub struct TilemapConfig {
    pub width: usize,
    pub height: usize,
    pub watering_holes: usize,
    pub watering_hole_radius: RangeInclusive<usize>,
    pub tree_density: f32,
}

impl Default for TilemapConfig {
    fn default() -> Self {
        Self {
            width: 18,
            height: 12,
            watering_holes: 3,
            watering_hole_radius: 2..=3,
            tree_density: 0.035,
        }
    }
}

#[derive(Clone)]
pub struct TilemapPlugin {
    config: TilemapConfig,
}

impl TilemapPlugin {
    pub fn new(config: TilemapConfig) -> Self {
        Self { config }
    }
}

impl Default for TilemapPlugin {
    fn default() -> Self {
        Self::new(TilemapConfig::default())
    }
}

impl Plugin for TilemapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.config.clone());
        app.add_systems(Startup, (load_tile_atlases, spawn_tile_map).chain());
    }
}

#[derive(Clone, Copy)]
enum TileKind {
    Grass,
    Water,
}

#[derive(Resource)]
struct TileAssets {
    layout: Handle<TextureAtlasLayout>,
    grass_texture: Handle<Image>,
    water_texture: Handle<Image>,
    tree_texture: Handle<Image>,
}

impl TileAssets {
    fn texture_for(&self, tile: TileKind) -> Handle<Image> {
        match tile {
            TileKind::Grass => self.grass_texture.clone(),
            TileKind::Water => self.water_texture.clone(),
        }
    }

    fn index_for(&self, tile: TileKind) -> usize {
        match tile {
            TileKind::Grass => GRASS_TILE_INDEX,
            TileKind::Water => WATER_TILE_INDEX,
        }
    }
}

fn load_tile_atlases(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let layout = layouts.add(TextureAtlasLayout::from_grid(
        Vec2::new(TILE_WIDTH, TILE_HEIGHT),
        ATLAS_COLUMNS,
        ATLAS_ROWS,
        None,
        None,
    ));

    let grass_texture = asset_server.load("tiles/terrain1_256x128.png");
    let water_texture = asset_server.load("tiles/water_256x128.png");
    let tree_texture = asset_server.load("sprites/tree.png");

    commands.insert_resource(TileAssets {
        layout,
        grass_texture,
        water_texture,
        tree_texture,
    });
}

fn spawn_tile_map(mut commands: Commands, assets: Res<TileAssets>, config: Res<TilemapConfig>) {
    if config.width == 0 || config.height == 0 {
        return;
    }

    let tiles = generate_tiles(&config);
    let mut rng = thread_rng();
    let tree_density = config.tree_density.clamp(0.0, 1.0) as f64;

    let map_origin_x = (config.width as f32 - 1.0) / 2.0;
    let map_origin_y = (config.height as f32 - 1.0) / 2.0;

    for y in 0..config.height {
        for x in 0..config.width {
            let tile_kind = tiles[tile_index(x, y, config.width)];

            let grid_x = x as f32 - map_origin_x;
            let grid_y = y as f32 - map_origin_y;

            let world_x = (grid_x - grid_y) * (TILE_WIDTH * 0.5);
            let world_y = -(grid_x + grid_y) * (TILE_HEIGHT * 0.5);

            let transform = Transform::from_translation(Vec3::new(world_x, world_y, 0.0));

            commands.spawn(SpriteSheetBundle {
                texture: assets.texture_for(tile_kind),
                atlas: TextureAtlas {
                    layout: assets.layout.clone(),
                    index: assets.index_for(tile_kind),
                },
                transform,
                ..default()
            });

            if matches!(tile_kind, TileKind::Grass) && rng.gen_bool(tree_density) {
                let mut tree_transform = Transform::from_translation(Vec3::new(
                    world_x,
                    world_y + TILE_HEIGHT * 0.25,
                    10.0,
                ));
                tree_transform.scale = Vec3::splat(0.6);

                commands.spawn(SpriteBundle {
                    texture: assets.tree_texture.clone(),
                    sprite: Sprite {
                        anchor: Anchor::BottomCenter,
                        ..default()
                    },
                    transform: tree_transform,
                    ..default()
                });
            }
        }
    }
}

fn generate_tiles(config: &TilemapConfig) -> Vec<TileKind> {
    let tile_count = config.width * config.height;
    if tile_count == 0 {
        return Vec::new();
    }

    let mut tiles = vec![TileKind::Grass; tile_count];
    let mut rng = thread_rng();

    let radius_range = config.watering_hole_radius.clone();
    let min_radius = *radius_range.start();
    let max_radius = *radius_range.end();

    if min_radius == 0 && max_radius == 0 {
        return tiles;
    }

    for _ in 0..config.watering_holes {
        let radius = rng.gen_range(radius_range.clone());
        if radius == 0 {
            continue;
        }

        let center_x = rng.gen_range(0..config.width);
        let center_y = rng.gen_range(0..config.height);

        carve_watering_hole(&mut tiles, config, center_x, center_y, radius);
    }

    tiles
}

fn carve_watering_hole(
    tiles: &mut [TileKind],
    config: &TilemapConfig,
    center_x: usize,
    center_y: usize,
    radius: usize,
) {
    let radius_sq = (radius * radius) as isize;

    let min_x = center_x.saturating_sub(radius);
    let max_x = (center_x + radius).min(config.width - 1);
    let min_y = center_y.saturating_sub(radius);
    let max_y = (center_y + radius).min(config.height - 1);

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = x as isize - center_x as isize;
            let dy = y as isize - center_y as isize;
            if dx * dx + dy * dy <= radius_sq {
                let index = tile_index(x, y, config.width);
                tiles[index] = TileKind::Water;
            }
        }
    }
}

fn tile_index(x: usize, y: usize, width: usize) -> usize {
    y * width + x
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config(width: usize, height: usize) -> TilemapConfig {
        TilemapConfig {
            width,
            height,
            watering_holes: 0,
            watering_hole_radius: 0..=0,
            tree_density: 0.0,
        }
    }

    #[test]
    fn tile_index_linearizes_coordinates() {
        let width = 7;
        assert_eq!(tile_index(0, 0, width), 0);
        assert_eq!(tile_index(3, 0, width), 3);
        assert_eq!(tile_index(0, 1, width), width);
        assert_eq!(tile_index(6, 4, width), 6 + width * 4);
    }

    #[test]
    fn carve_watering_hole_marks_disc_area() {
        let mut tiles = vec![TileKind::Grass; 25];
        let config = test_config(5, 5);

        carve_watering_hole(&mut tiles, &config, 2, 2, 1);

        let expected_water_positions = [
            (2, 2),
            (1, 2),
            (3, 2),
            (2, 1),
            (2, 3),
        ];

        for &(x, y) in &expected_water_positions {
            let index = tile_index(x, y, config.width);
            assert!(matches!(tiles[index], TileKind::Water));
        }

        assert!(matches!(
            tiles[tile_index(0, 0, config.width)],
            TileKind::Grass
        ));
    }

    #[test]
    fn carve_watering_hole_handles_edges() {
        let mut tiles = vec![TileKind::Grass; 9];
        let config = test_config(3, 3);

        carve_watering_hole(&mut tiles, &config, 0, 0, 2);

        let expected_water_positions = [
            (0, 0),
            (1, 0),
            (0, 1),
            (1, 1),
            (2, 0),
            (0, 2),
        ];

        for &(x, y) in &expected_water_positions {
            let index = tile_index(x, y, config.width);
            assert!(matches!(tiles[index], TileKind::Water));
        }
    }

    #[test]
    fn generate_tiles_all_grass_when_radius_zero() {
        let config = TilemapConfig {
            width: 6,
            height: 6,
            watering_holes: 10,
            watering_hole_radius: 0..=0,
            tree_density: 0.5,
        };

        let tiles = generate_tiles(&config);
        assert_eq!(tiles.len(), config.width * config.height);
        assert!(tiles
            .iter()
            .all(|tile| matches!(tile, TileKind::Grass)));
    }

    #[test]
    fn generate_tiles_respects_zero_dimensions() {
        let config = TilemapConfig {
            width: 0,
            height: 5,
            ..test_config(0, 0)
        };

        let tiles = generate_tiles(&config);
        assert!(tiles.is_empty());
    }
}
