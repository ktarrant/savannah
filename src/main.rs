mod tilemap;

use bevy::prelude::*;
use tilemap::{TilemapConfig, TilemapPlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(TilemapPlugin::new(TilemapConfig {
            width: 32,
            height: 32,
            watering_holes: 4,
            tree_density: 0.02,
            ..Default::default()
        }))
        .add_systems(Startup, setup_camera)
        .run();
}

fn setup_camera(mut commands: Commands, config: Res<TilemapConfig>) {
    commands.insert_resource(ClearColor(Color::rgb(0.04, 0.05, 0.08)));

    let diagonal = (config.width + config.height) as f32;
    let scale = (diagonal / 25.0).max(2.4);

    commands.spawn(Camera2dBundle {
        transform: Transform::from_xyz(0.0, 0.0, 1000.0),
        projection: OrthographicProjection { scale, ..default() },
        ..default()
    });
}
