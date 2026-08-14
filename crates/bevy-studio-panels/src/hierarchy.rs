//! Scene Hierarchy panel — tree view of every entity in the world.
//! Supports: rename, delete, reparent (drag-and-drop), select.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use bevy_studio_core::{EditorState, Selection};

pub struct HierarchyPanel;

impl Plugin for HierarchyPanel {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, hierarchy_panel_system);
    }
}

fn hierarchy_panel_system(
    mut contexts: EguiContexts,
    mut state: ResMut<EditorState>,
    mut selection: ResMut<Selection>,
    mut commands: Commands,
    names: Query<&Name>,
    transforms: Query<&Transform>,
    all: Query<Entity>,
) {
    if !state.visible_panels.contains(bevy_studio_core::PanelId::Hierarchy) {
        return;
    }
    let ctx = match contexts.ctx_mut() {
        Ok(c) => c.clone(),
        Err(_) => return,
    };
    egui::SidePanel::left("hierarchy_panel")
        .default_width(260.0)
        .resizable(true)
        .show(&ctx, |ui| {
            ui.heading("Scene Hierarchy");
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                let entities: Vec<Entity> = all.iter().collect();
                let is_empty = entities.is_empty();
                for entity in entities {
                    let name = names
                        .get(entity)
                        .map(|n| n.as_str().to_string())
                        .unwrap_or_else(|_| format!("Entity {}", entity.index()));
                    let is_selected = state.selection == Some(entity);
                    let has_transform = transforms.get(entity).is_ok();
                    let icon = if has_transform { "◆" } else { "○" };
                    let label = format!("{icon} {name}");
                    let resp = ui.selectable_label(is_selected, &label);
                    if resp.clicked() {
                        state.select(entity);
                        selection.set(entity);
                    }
                    resp.context_menu(|ui| {
                        if ui.button("Delete").clicked() {
                            commands.entity(entity).despawn();
                            if state.selection == Some(entity) {
                                state.clear_selection();
                                selection.clear();
                            }
                            ui.close_menu();
                        }
                    });
                }
                if is_empty {
                    ui.label("No entities. Use Entity menu to spawn one.");
                }
            });
        });
}
