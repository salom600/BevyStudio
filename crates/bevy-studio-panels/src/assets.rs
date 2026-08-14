//! Asset browser panel — walks the `assets/` directory and shows a tree.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use std::path::PathBuf;

pub struct AssetsPanel;

impl Plugin for AssetsPanel {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, assets_panel_system);
    }
}

fn assets_panel_system(mut contexts: EguiContexts) {
    let ctx = match contexts.ctx_mut() {
        Ok(c) => c.clone(),
        Err(_) => return,
    };
    egui::TopBottomPanel::bottom("assets_panel")
        .default_height(140.0)
        .resizable(true)
        .show(&ctx, |ui| {
            ui.heading("Assets");
            ui.separator();
            egui::ScrollArea::horizontal().show(ui, |ui| {
                let path = PathBuf::from("assets");
                if !path.exists() {
                    ui.label("No assets/ directory. Create one to browse.");
                    return;
                }
                walk_assets(ui, &path, 0);
            });
        });
}

fn walk_assets(ui: &mut egui::Ui, path: &std::path::Path, depth: u32) {
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    let mut entries: Vec<_> = entries.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().to_string();
        let p = entry.path();
        let is_dir = p.is_dir();
        let indent = "  ".repeat(depth as usize);
        let icon = if is_dir { "📁" } else { "📄" };
        if ui.button(format!("{indent}{icon} {name}")).clicked() && !is_dir {
            log::info!("asset clicked: {}", p.display());
        }
        if is_dir {
            walk_assets(ui, &p, depth + 1);
        }
    }
}
