//! Inspector panel — shows the selected entity's components.
//! v0.1 uses a simple read-only display. v0.2 will use bevy_inspector_egui's
//! `WorldInspector` for full reflection-based editing.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use bevy_studio_core::EditorState;

pub struct InspectorPanel;

impl Plugin for InspectorPanel {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, inspector_panel_system);
    }
}

fn inspector_panel_system(
    mut contexts: EguiContexts,
    state: Res<EditorState>,
    transforms: Query<&Transform>,
    names: Query<&Name>,
    lights_dir: Query<&DirectionalLight>,
    lights_pt: Query<&PointLight>,
) {
    if !state.visible_panels.contains(bevy_studio_core::PanelId::Inspector) {
        return;
    }
    let ctx = match contexts.ctx_mut() {
        Ok(c) => c.clone(),
        Err(_) => return,
    };
    egui::SidePanel::right("inspector_panel")
        .default_width(320.0)
        .resizable(true)
        .show(&ctx, |ui| {
            ui.heading("Inspector");
            ui.separator();
            let Some(selected) = state.selection else {
                ui.label("No entity selected.");
                return;
            };
            ui.label(format!("Entity #{}", selected.index()));
            ui.separator();

            if let Ok(name) = names.get(selected) {
                ui.label(format!("Name: {}", name.as_str()));
            } else {
                ui.label("Name: (unnamed)");
            }

            if let Ok(t) = transforms.get(selected) {
                ui.heading("Transform");
                ui.label(format!("Translation: ({:.2}, {:.2}, {:.2})",
                    t.translation.x, t.translation.y, t.translation.z));
                ui.label(format!("Rotation: ({:.2}, {:.2}, {:.2}, {:.2})",
                    t.rotation.x, t.rotation.y, t.rotation.z, t.rotation.w));
                ui.label(format!("Scale: ({:.2}, {:.2}, {:.2})",
                    t.scale.x, t.scale.y, t.scale.z));
            }

            if let Ok(l) = lights_dir.get(selected) {
                ui.heading("Directional Light");
                ui.label(format!("Illuminance: {:.2}", l.illuminance));
            }

            if let Ok(l) = lights_pt.get(selected) {
                ui.heading("Point Light");
                ui.label(format!("Intensity: {:.2}", l.intensity));
                ui.label(format!("Range: {:.2}", l.range));
                ui.label(format!("Radius: {:.2}", l.radius));
            }

            ui.separator();
            ui.label("(v0.2 will add full reflection-based editing via bevy_inspector_egui)");
        });
}
