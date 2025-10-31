use bevy::math::primitives::Rectangle;
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{AsBindGroup, ShaderRef};
use bevy::sprite::{Material2d, Material2dPlugin, MaterialMesh2dBundle, Mesh2dHandle};

use crate::PanCamera;

const OVERLAY_MESH_SIZE: f32 = 10_000.0;

#[derive(Resource, Debug, Clone, Copy)]
pub struct SunLight {
    pub brightness: f32,
}

impl Default for SunLight {
    fn default() -> Self {
        Self { brightness: 1.0 }
    }
}

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub enum DayNightSystemSet {
    Update,
}

pub struct DayNightPlugin {
    cycle_duration: f32,
}

impl DayNightPlugin {
    pub fn new(cycle_duration: f32) -> Self {
        Self { cycle_duration }
    }
}

impl Default for DayNightPlugin {
    fn default() -> Self {
        Self {
            cycle_duration: 120.0,
        }
    }
}

impl Plugin for DayNightPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<DayNightOverlayMaterial>::default())
            .insert_resource(TimeOfDay {
                elapsed: 0.0,
                cycle_duration: self.cycle_duration,
            })
            .insert_resource(SunLight::default())
            .configure_sets(Update, DayNightSystemSet::Update)
            .add_systems(Startup, spawn_overlay)
            .add_systems(
                Update,
                (
                    advance_time_of_day,
                    update_overlay_tint,
                    sync_overlay_with_camera,
                    update_sunlight,
                )
                    .chain()
                    .in_set(DayNightSystemSet::Update),
            );
    }
}

#[derive(Resource)]
struct TimeOfDay {
    elapsed: f32,
    cycle_duration: f32,
}

impl TimeOfDay {
    fn progress(&self) -> f32 {
        if self.cycle_duration <= 0.0 {
            return 0.0;
        }
        (self.elapsed / self.cycle_duration).fract()
    }
}

#[derive(Component)]
struct DayNightOverlay;

#[derive(Asset, AsBindGroup, TypePath, Clone)]
struct DayNightOverlayMaterial {
    #[uniform(0)]
    color: Vec4,
}

impl Material2d for DayNightOverlayMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/day_night_overlay.wgsl".into()
    }
}

fn spawn_overlay(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<DayNightOverlayMaterial>>,
) {
    let mesh = meshes.add(Mesh::from(Rectangle::new(
        OVERLAY_MESH_SIZE,
        OVERLAY_MESH_SIZE,
    )));

    let material = materials.add(DayNightOverlayMaterial {
        color: tint_for_progress(0.0),
    });

    commands.spawn((
        MaterialMesh2dBundle {
            mesh: Mesh2dHandle(mesh),
            material,
            transform: Transform::from_translation(Vec3::new(0.0, 0.0, 50.0)),
            ..default()
        },
        DayNightOverlay,
    ));
}

fn advance_time_of_day(time: Res<Time>, mut cycle: ResMut<TimeOfDay>) {
    cycle.elapsed += time.delta_seconds();
    if cycle.elapsed >= cycle.cycle_duration {
        cycle.elapsed = cycle.elapsed % cycle.cycle_duration;
    }
}

fn update_overlay_tint(
    cycle: Res<TimeOfDay>,
    mut materials: ResMut<Assets<DayNightOverlayMaterial>>,
    overlay_query: Query<&Handle<DayNightOverlayMaterial>, With<DayNightOverlay>>,
) {
    if !cycle.is_changed() {
        return;
    }

    let tint = tint_for_progress(cycle.progress());

    for handle in &overlay_query {
        if let Some(material) = materials.get_mut(handle) {
            material.color = tint;
        }
    }
}

fn sync_overlay_with_camera(
    camera_query: Query<&Transform, (With<PanCamera>, Without<DayNightOverlay>)>,
    mut overlay_query: Query<&mut Transform, (With<DayNightOverlay>, Without<PanCamera>)>,
) {
    let Ok(camera_transform) = camera_query.get_single() else {
        return;
    };

    let Ok(mut overlay_transform) = overlay_query.get_single_mut() else {
        return;
    };

    overlay_transform.translation.x = camera_transform.translation.x;
    overlay_transform.translation.y = camera_transform.translation.y;
    overlay_transform.translation.z = 50.0;
}

fn update_sunlight(cycle: Res<TimeOfDay>, mut sun_light: ResMut<SunLight>) {
    sun_light.brightness = sun_brightness_for_progress(cycle.progress());
}

fn tint_for_progress(progress: f32) -> Vec4 {
    let p = progress.rem_euclid(1.0);

    let (start, end, t) = if p < 0.25 {
        (
            color_linear_rgba(1.0, 0.8, 0.55, 0.18),
            color_linear_rgba(0.0, 0.0, 0.0, 0.0),
            p / 0.25,
        )
    } else if p < 0.5 {
        (
            color_linear_rgba(0.0, 0.0, 0.0, 0.0),
            color_linear_rgba(0.95, 0.4, 0.2, 0.18),
            (p - 0.25) / 0.25,
        )
    } else if p < 0.75 {
        (
            color_linear_rgba(0.95, 0.4, 0.2, 0.18),
            color_linear_rgba(0.1, 0.18, 0.4, 0.32),
            (p - 0.5) / 0.25,
        )
    } else {
        (
            color_linear_rgba(0.1, 0.18, 0.4, 0.32),
            color_linear_rgba(1.0, 0.8, 0.55, 0.2),
            (p - 0.75) / 0.25,
        )
    };

    lerp_linear_rgba(start, end, t.clamp(0.0, 1.0))
}

fn sun_brightness_for_progress(progress: f32) -> f32 {
    let p = progress.rem_euclid(1.0);

    let (start, end, t) = if p < 0.25 {
        (0.2, 0.8, p / 0.25)
    } else if p < 0.5 {
        (0.8, 1.0, (p - 0.25) / 0.25)
    } else if p < 0.75 {
        (1.0, 0.45, (p - 0.5) / 0.25)
    } else {
        (0.45, 0.2, (p - 0.75) / 0.25)
    };

    start + (end - start) * t.clamp(0.0, 1.0)
}

fn color_linear_rgba(r: f32, g: f32, b: f32, a: f32) -> Vec4 {
    Vec4::from_array(Color::rgba(r, g, b, a).as_linear_rgba_f32())
}

fn lerp_linear_rgba(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    a + (b - a) * t
}
