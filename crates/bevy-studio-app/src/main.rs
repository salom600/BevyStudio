//! BevyStudio — the editor binary.
//!
//! Boots Bevy with `DefaultPlugins`, attaches the editor plugins, and runs the
//! main loop. The actual UI lives in `bevy-studio-panels`.

use bevy::prelude::*;
use bevy_egui::EguiPlugin;
use bevy_studio_core::EditorPlugin;
use bevy_studio_panels::PanelsPlugin;

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp(None)
        .init();

    log::info!("BevyStudio v0.1.0 starting up");

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "BevyStudio — Editor for Bevy".into(),
                resolution: (1600_u32, 900_u32).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .add_plugins(EditorPlugin)
        .add_plugins(PanelsPlugin)
        .add_systems(Startup, seed_demo_scene)
        .run();
}

/// Seed a minimal demo scene so the editor shows something on first launch:
/// a ground plane + a couple of cubes + a directional light + a camera.
fn seed_demo_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Ground.
    commands.spawn((
        Name::new("Ground"),
        Mesh3d(meshes.add(Mesh::from(Plane3d::default().mesh().size(20.0, 20.0)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 0.32, 0.30),
            ..default()
        })),
    ));

    // A couple of cubes.
    commands.spawn((
        Name::new("Cube 1"),
        Mesh3d(meshes.add(Mesh::from(Cuboid::from_length(1.0)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.8, 0.4, 0.2),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.5, 0.0),
    ));
    commands.spawn((
        Name::new("Cube 2"),
        Mesh3d(meshes.add(Mesh::from(Cuboid::from_length(1.0)))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.6, 0.85),
            ..default()
        })),
        Transform::from_xyz(2.0, 0.5, 1.0),
    ));

    // Directional light.
    commands.spawn((
        Name::new("Sun"),
        DirectionalLight::default(),
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -1.0, 0.5, 0.0)),
    ));

    // Editor camera.
    commands.spawn((
        Name::new("Editor Camera"),
        Camera3d::default(),
        Transform::from_xyz(5.0, 5.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
