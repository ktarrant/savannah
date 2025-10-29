use bevy::prelude::*;
use bevy::sprite::{SpriteSheetBundle, TextureAtlas, TextureAtlasLayout};

const MAP_WIDTH: usize = 12;
const MAP_HEIGHT: usize = 12;
const TILE_WIDTH: f32 = 256.0;
const TILE_HEIGHT: f32 = 128.0;
const ATLAS_COLUMNS: usize = 6;
const ATLAS_ROWS: usize = 3;
const GRASS_TILE_INDEX: usize = 0;
const WATER_TILE_INDEX: usize = 0;

const MAP_LAYOUT: [&str; MAP_HEIGHT] = [
    "GGGGGGGGGGGG",
    "GGGGGGGGGGGG",
    "GGGGGGGGGGGG",
    "GGGGGGGGGGGG",
    "GGGGGGGGGGGG",
    "GGGGWWWWGGGG",
    "GGGGWWWWGGGG",
    "GGGGWWWWGGGG",
    "GGGGWWWWGGGG",
    "GGGGGGGGGGGG",
    "GGGGGGGGGGGG",
    "GGGGGGGGGGGG",
];

#[derive(Clone, Copy)]
enum TileKind {
    Grass,
    Water,
}

impl TileKind {
    fn from_char(symbol: char) -> Self {
        match symbol {
            'G' => TileKind::Grass,
            'W' => TileKind::Water,
            other => panic!("Unsupported tile symbol: {other}"),
        }
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(
            Startup,
            (setup_camera, load_tile_atlases, spawn_tile_map).chain(),
        )
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.insert_resource(ClearColor(Color::rgb(0.04, 0.05, 0.08)));
    commands.spawn(Camera2dBundle {
        transform: Transform::from_xyz(0.0, 200.0, 1000.0),
        ..default()
    });
}

#[derive(Resource)]
struct TileAtlases {
    layout: Handle<TextureAtlasLayout>,
    grass_texture: Handle<Image>,
    water_texture: Handle<Image>,
}

impl TileAtlases {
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

    commands.insert_resource(TileAtlases {
        layout,
        grass_texture,
        water_texture,
    });
}

fn spawn_tile_map(mut commands: Commands, atlases: Res<TileAtlases>) {
    let map_origin_x = (MAP_WIDTH as f32 - 1.0) / 2.0;
    let map_origin_y = (MAP_HEIGHT as f32 - 1.0) / 2.0;

    for (row_index, row) in MAP_LAYOUT.iter().enumerate() {
        assert!(
            row.len() == MAP_WIDTH,
            "Row {row_index} has unexpected length {}",
            row.len()
        );

        for (column_index, symbol) in row.chars().enumerate() {
            let tile_kind = TileKind::from_char(symbol);

            let grid_x = column_index as f32 - map_origin_x;
            let grid_y = row_index as f32 - map_origin_y;

            let world_x = (grid_x - grid_y) * (TILE_WIDTH * 0.5);
            let world_y = -(grid_x + grid_y) * (TILE_HEIGHT * 0.5);

            let transform = Transform::from_translation(Vec3::new(world_x, world_y, 0.0));

            commands.spawn(SpriteSheetBundle {
                texture: atlases.texture_for(tile_kind),
                atlas: TextureAtlas {
                    layout: atlases.layout.clone(),
                    index: atlases.index_for(tile_kind),
                },
                transform,
                ..default()
            });
        }
    }
}
