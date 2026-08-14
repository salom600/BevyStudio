//! 3D Viewport panel — shows the rendered scene with an orbit camera.
//! Currently delegates rendering to Bevy's own Camera3d; the egui panel just
//! holds the area where the render target is displayed. Click-to-select entities.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use bevy_studio_core::EditorState;

pub struct ViewportPanel;

impl Plugin for ViewportPanel {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, viewport_panel_system);
    }
}

fn viewport_panel_system(
    mut contexts: EguiContexts,
    state: Res<EditorState>,
) {
    if !state.visible_panels.contains(bevy_studio_core::PanelId::Viewport) {
        return;
    }
    let ctx = match contexts.ctx_mut() {
        Ok(c) => c.clone(),
        Err(_) => return,
    };
    egui::CentralPanel::default().show(&ctx, |ui: &mut egui::Ui| {
        ui.heading("3D Viewport");
        ui.separator();
        ui.label(
            egui::RichText::new(
                "The Bevy render surface is attached here.\n\
                 Spawn entities via the Entity menu, then select them in the Hierarchy panel.",
            )
            .color(egui::Color32::LIGHT_BLUE),
        );
        ui.separator();
        ui.label(format!("Grid: {}", if state.show_grid { "on" } else { "off" }));
        ui.label(format!("Gizmos: {}", if state.show_gizmos { "on" } else { "off" }));
    });
}
