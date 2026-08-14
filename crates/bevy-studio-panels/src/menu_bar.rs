//! Top menu bar — File / Edit / View / Entity / Help.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use bevy_studio_core::EditorState;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct MenuBarPanel;

impl Plugin for MenuBarPanel {
    fn build(&self, app: &mut App) {
        app.insert_resource(PendingActions(Mutex::new(Vec::new())));
        app.add_systems(Update, menu_bar_system);
        // Apply actions in an exclusive system so we can pass &mut World to
        // save_scene / load_scene / spawn_primitive.
        app.add_systems(Update, apply_pending_actions);
    }
}

/// Pending menu actions, shared between the egui system (producer) and the
/// exclusive apply system (consumer). Stored in a Mutex so the egui system
/// can be a regular system param.
#[derive(Resource)]
struct PendingActions(Mutex<Vec<MenuAction>>);

#[derive(Clone, Copy)]
enum Primitive {
    Cube,
    Sphere,
    Plane,
    DirectionalLight,
    PointLight,
    Camera,
}

enum MenuAction {
    NewScene,
    Open,
    Save,
    SaveAs,
    Exit,
    Spawn(Primitive),
}

fn menu_bar_system(
    mut contexts: EguiContexts,
    mut state: ResMut<EditorState>,
    pending: Res<PendingActions>,
) {
    let Ok(ctx) = contexts.ctx_mut() else { return; };
    let ctx = ctx.clone();
    let mut action: Option<MenuAction> = None;
    egui::TopBottomPanel::top("menu_bar").show(&ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            file_menu(ui, &mut state, &mut action);
            edit_menu(ui, &mut state);
            view_menu(ui, &mut state);
            entity_menu(ui, &mut action);
            help_menu(ui);
        });
    });
    if let Some(a) = action {
        pending.0.lock().unwrap().push(a);
    }
}

fn apply_pending_actions(world: &mut World) {
    // Get the pending actions out of the resource.
    let actions: Vec<MenuAction> = {
        let pending = world.resource::<PendingActions>();
        let mut guard = pending.0.lock().unwrap();
        std::mem::take(&mut *guard)
    };
    if actions.is_empty() {
        return;
    }
    // Snapshot the current scene_path so we don't hold a borrow on EditorState
    // while calling functions that need &mut World.
    let current_path = world.resource::<EditorState>().scene_path.clone();
    let mut exit_requested = false;
    let mut new_path: Option<PathBuf> = current_path.clone();
    let mut logs: Vec<(bevy_studio_core::state::ConsoleLevel, String)> = Vec::new();
    let mut dirty = false;
    for action in actions {
        match action {
            MenuAction::NewScene => {
                clear_scene(world);
                new_path = None;
                dirty = false;
                logs.push((
                    bevy_studio_core::state::ConsoleLevel::Info,
                    "New scene".to_string(),
                ));
            }
            MenuAction::Open => {
                let path = PathBuf::from("scene.ron");
                match bevy_studio_core::load_scene(world, &path) {
                    Ok(n) => {
                        new_path = Some(path);
                        dirty = false;
                        logs.push((
                            bevy_studio_core::state::ConsoleLevel::Info,
                            format!("Loaded scene with {n} entities"),
                        ));
                    }
                    Err(e) => {
                        logs.push((
                            bevy_studio_core::state::ConsoleLevel::Error,
                            format!("Load failed: {e}"),
                        ));
                    }
                }
            }
            MenuAction::Save => {
                let path = current_path
                    .clone()
                    .unwrap_or_else(|| PathBuf::from("scene.ron"));
                match bevy_studio_core::save_scene(world, &path) {
                    Ok(n) => {
                        new_path = Some(path);
                        dirty = false;
                        logs.push((
                            bevy_studio_core::state::ConsoleLevel::Info,
                            format!("Saved {n} entities"),
                        ));
                    }
                    Err(e) => {
                        logs.push((
                            bevy_studio_core::state::ConsoleLevel::Error,
                            format!("Save failed: {e}"),
                        ));
                    }
                }
            }
            MenuAction::SaveAs => {
                let path = PathBuf::from("scene.ron");
                match bevy_studio_core::save_scene(world, &path) {
                    Ok(n) => {
                        new_path = Some(path);
                        dirty = false;
                        logs.push((
                            bevy_studio_core::state::ConsoleLevel::Info,
                            format!("Saved {n} entities"),
                        ));
                    }
                    Err(e) => {
                        logs.push((
                            bevy_studio_core::state::ConsoleLevel::Error,
                            format!("Save failed: {e}"),
                        ));
                    }
                }
            }
            MenuAction::Exit => {
                exit_requested = true;
            }
            MenuAction::Spawn(p) => {
                spawn_primitive(world, p);
            }
        }
    }
    // Apply state mutations now (no other &mut World borrow outstanding).
    let mut state = world.resource_mut::<EditorState>();
    state.scene_path = new_path;
    state.dirty = dirty;
    for (level, msg) in logs {
        state.log(level, msg);
    }
    if exit_requested {
        // Send AppExit via world (we just released the state borrow).
        drop(state);
        world.write_message(AppExit::Success);
    }
}

fn file_menu(ui: &mut egui::Ui, state: &mut EditorState, action: &mut Option<MenuAction>) {
    ui.menu_button("File", |ui| {
        if ui.button("New Scene").clicked() {
            *action = Some(MenuAction::NewScene);
            ui.close_menu();
        }
        if ui.button("Open scene.ron").clicked() {
            *action = Some(MenuAction::Open);
            ui.close_menu();
        }
        if ui.button("Save").clicked() {
            *action = Some(MenuAction::Save);
            ui.close_menu();
        }
        if ui.button("Save As scene.ron").clicked() {
            *action = Some(MenuAction::SaveAs);
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Exit").clicked() {
            *action = Some(MenuAction::Exit);
            ui.close_menu();
        }
    });
}

fn edit_menu(ui: &mut egui::Ui, _state: &mut EditorState) {
    ui.menu_button("Edit", |ui| {
        ui.label("Undo (TODO v0.2)");
        ui.label("Redo (TODO v0.2)");
        ui.separator();
        ui.label("Duplicate Selected (Ctrl+D) — TODO");
        ui.label("Delete Selected (Del) — via Hierarchy right-click");
    });
}

fn view_menu(ui: &mut egui::Ui, state: &mut EditorState) {
    ui.menu_button("View", |ui| {
        for id in bevy_studio_core::PanelId::all() {
            let mut on = state.visible_panels.contains(*id);
            if ui.checkbox(&mut on, id.label()).changed() {
                state.toggle_panel(*id);
            }
        }
        ui.separator();
        ui.checkbox(&mut state.show_grid, "Show Grid");
        ui.checkbox(&mut state.show_gizmos, "Show Gizmos");
    });
}

fn entity_menu(ui: &mut egui::Ui, action: &mut Option<MenuAction>) {
    ui.menu_button("Entity", |ui| {
        if ui.button("Empty Entity").clicked() {
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Cube").clicked() {
            *action = Some(MenuAction::Spawn(Primitive::Cube));
            ui.close_menu();
        }
        if ui.button("Sphere").clicked() {
            *action = Some(MenuAction::Spawn(Primitive::Sphere));
            ui.close_menu();
        }
        if ui.button("Plane").clicked() {
            *action = Some(MenuAction::Spawn(Primitive::Plane));
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Directional Light").clicked() {
            *action = Some(MenuAction::Spawn(Primitive::DirectionalLight));
            ui.close_menu();
        }
        if ui.button("Point Light").clicked() {
            *action = Some(MenuAction::Spawn(Primitive::PointLight));
            ui.close_menu();
        }
        if ui.button("Camera").clicked() {
            *action = Some(MenuAction::Spawn(Primitive::Camera));
            ui.close_menu();
        }
    });
}

fn help_menu(ui: &mut egui::Ui) {
    ui.menu_button("Help", |ui| {
        ui.label("BevyStudio v0.1.0");
        ui.label("A Unity/Godot-style editor for Bevy.");
        ui.separator();
        ui.hyperlink_to("Repository", "https://github.com/salom600/BevyStudio");
        ui.hyperlink_to("Bevy Docs", "https://bevyengine.org/learn/");
    });
}

fn spawn_primitive(world: &mut World, prim: Primitive) {
    use bevy::prelude::*;
    let mesh_handle = {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        match prim {
            Primitive::Cube => meshes.add(Mesh::from(Cuboid::from_length(1.0))),
            Primitive::Sphere => meshes.add(Mesh::from(Sphere::new(0.5))),
            Primitive::Plane => meshes.add(Mesh::from(Plane3d::default().mesh().size(10.0, 10.0))),
            _ => Handle::default(),
        }
    };
    let mat_handle = {
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        match prim {
            Primitive::Cube => materials.add(StandardMaterial {
                base_color: Color::srgb(0.8, 0.5, 0.3),
                ..default()
            }),
            Primitive::Sphere => materials.add(StandardMaterial {
                base_color: Color::srgb(0.3, 0.6, 0.85),
                ..default()
            }),
            Primitive::Plane => materials.add(StandardMaterial {
                base_color: Color::srgb(0.35, 0.35, 0.32),
                ..default()
            }),
            _ => Handle::default(),
        }
    };
    match prim {
        Primitive::Cube | Primitive::Sphere | Primitive::Plane => {
            let name = match prim {
                Primitive::Cube => "Cube",
                Primitive::Sphere => "Sphere",
                Primitive::Plane => "Plane",
                _ => unreachable!(),
            };
            world.commands().spawn((
                Name::new(name),
                Transform::default(),
                Visibility::default(),
                Mesh3d(mesh_handle),
                MeshMaterial3d(mat_handle),
            ));
        }
        Primitive::DirectionalLight => {
            world.commands().spawn((
                Name::new("Directional Light"),
                Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -1.0, 0.5, 0.0)),
                DirectionalLight::default(),
            ));
        }
        Primitive::PointLight => {
            world.commands().spawn((
                Name::new("Point Light"),
                Transform::from_xyz(0.0, 5.0, 0.0),
                PointLight::default(),
            ));
        }
        Primitive::Camera => {
            world.commands().spawn((
                Name::new("Camera"),
                Transform::from_xyz(0.0, 5.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
                Camera3d::default(),
            ));
        }
    }
}

fn clear_scene(world: &mut World) {
    let snapshot: Vec<Entity> = {
        let mut q = world.query_filtered::<Entity, With<Transform>>();
        q.iter(world).collect()
    };
    for e in snapshot {
        world.commands().entity(e).despawn();
    }
}
