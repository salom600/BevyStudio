//! Console panel — captures log output from `log::Log` and displays it with
//! color-coded levels.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use bevy_studio_core::EditorState;

pub struct ConsolePanel;

impl Plugin for ConsolePanel {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, console_panel_system);
    }
}

fn console_panel_system(
    mut contexts: EguiContexts,
    state: Res<EditorState>,
) {
    if !state.visible_panels.contains(bevy_studio_core::PanelId::Console) {
        return;
    }
    let ctx = match contexts.ctx_mut() {
        Ok(c) => c.clone(),
        Err(_) => return,
    };
    egui::TopBottomPanel::bottom("console_panel")
        .default_height(180.0)
        .resizable(true)
        .show(&ctx, |ui| {
            ui.heading("Console");
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                if state.console_lines.is_empty() {
                    ui.label("(no log output yet)");
                }
                for line in &state.console_lines {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(line.level_str()).color(line.level_color()).monospace());
                        ui.label(egui::RichText::new(&line.msg).monospace());
                    });
                }
            });
        });
}
