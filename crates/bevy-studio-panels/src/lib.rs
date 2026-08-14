//! bevy-studio-panels — the dockable UI panels for BevyStudio.
//!
//! Each panel is a Bevy plugin that renders an `egui` window. The
//! [`PanelsPlugin`] bundles all of them together. Individual panels can also
//! be added on their own if you only want some of them.

pub mod assets;
pub mod console;
pub mod hierarchy;
pub mod inspector;
pub mod menu_bar;
pub mod viewport;

pub use assets::AssetsPanel;
pub use console::ConsolePanel;
pub use hierarchy::HierarchyPanel;
pub use inspector::InspectorPanel;
pub use menu_bar::MenuBarPanel;
pub use viewport::ViewportPanel;

use bevy::prelude::*;

/// Bundle all panels + setup systems.
pub struct PanelsPlugin;

impl Plugin for PanelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MenuBarPanel,
            HierarchyPanel,
            InspectorPanel,
            ViewportPanel,
            ConsolePanel,
            AssetsPanel,
        ));
    }
}
