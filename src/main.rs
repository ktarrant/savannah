mod day_night;
mod tilemap;

use bevy::prelude::*;
use day_night::DayNightPlugin;
use tilemap::{TilemapConfig, TilemapPlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(DayNightPlugin::new(160.0))
        .add_plugins(TilemapPlugin::new(TilemapConfig {
            width: 32,
            height: 32,
            watering_holes: 4,
            tree_density: 0.02,
            ..Default::default()
        }))
        .add_systems(Startup, setup_camera)
        .add_systems(Update, pan_camera)
        .run();
}

fn setup_camera(mut commands: Commands, config: Res<TilemapConfig>) {
    commands.insert_resource(ClearColor(Color::rgb(0.04, 0.05, 0.08)));

    let diagonal = (config.width + config.height) as f32;
    let scale = (diagonal / 25.0).max(2.4);

    commands.spawn((
        Camera2dBundle {
            transform: Transform::from_xyz(0.0, 0.0, 1000.0),
            projection: OrthographicProjection { scale, ..default() },
            ..default()
        },
        PanCamera,
    ));
}

#[derive(Component)]
pub struct PanCamera;

fn pan_camera(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut cameras: Query<&mut Transform, With<PanCamera>>,
    time: Res<Time>,
) {
    let mut movement = Vec3::ZERO;

    if keyboard.pressed(KeyCode::ArrowUp) {
        movement.y += 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowDown) {
        movement.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowLeft) {
        movement.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::ArrowRight) {
        movement.x += 1.0;
    }

    if movement == Vec3::ZERO {
        return;
    }

    movement = movement.normalize() * 1200.0 * time.delta_seconds();

    for mut transform in &mut cameras {
        transform.translation += movement;
    }
}
