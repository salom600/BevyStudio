//! Shared editor state — what's selected, which panels are visible, etc.

use bevy::prelude::*;
use std::collections::HashSet;

/// Identifiers for the dockable panels. Used to toggle visibility.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum PanelId {
    Hierarchy,
    Inspector,
    Viewport,
    Console,
    Assets,
}

impl PanelId {
    pub fn label(&self) -> &'static str {
        match self {
            PanelId::Hierarchy => "Scene Hierarchy",
            PanelId::Inspector => "Inspector",
            PanelId::Viewport => "Viewport",
            PanelId::Console => "Console",
            PanelId::Assets => "Assets",
        }
    }

    pub fn all() -> &'static [PanelId] {
        &[
            PanelId::Hierarchy,
            PanelId::Inspector,
            PanelId::Viewport,
            PanelId::Console,
            PanelId::Assets,
        ]
    }
}

/// The singleton resource that holds all editor-wide state.
/// Panels read from this each frame and write back user interactions.
#[derive(Resource, Default)]
pub struct EditorState {
    /// Currently selected entity (None = nothing selected).
    pub selection: Option<Entity>,
    /// Which panels are visible. Defaults to all.
    pub visible_panels: VisiblePanels,
    /// Path of the scene file currently loaded (None = unsaved).
    pub scene_path: Option<std::path::PathBuf>,
    /// Whether the scene has unsaved changes.
    pub dirty: bool,
    /// Console log lines captured from `log::Log`.
    pub console_lines: Vec<ConsoleLine>,
    /// Whether the viewport should show the grid.
    pub show_grid: bool,
    /// Whether the viewport should show entity gizmos.
    pub show_gizmos: bool,
}

impl EditorState {
    pub fn toggle_panel(&mut self, id: PanelId) {
        if self.visible_panels.contains(id) {
            self.visible_panels.0.remove(&id);
        } else {
            self.visible_panels.0.insert(id);
        }
    }

    pub fn select(&mut self, entity: Entity) {
        self.selection = Some(entity);
    }

    pub fn clear_selection(&mut self) {
        self.selection = None;
    }

    pub fn log(&mut self, level: ConsoleLevel, msg: impl Into<String>) {
        self.console_lines.push(ConsoleLine {
            level,
            msg: msg.into(),
            time: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
        });
        // Keep the console capped so it doesn't grow unbounded.
        if self.console_lines.len() > 500 {
            self.console_lines.drain(0..100);
        }
    }
}

/// A set of visible panels. Default = all panels visible.
#[derive(Resource)]
pub struct VisiblePanels(pub HashSet<PanelId>);

impl Default for VisiblePanels {
    fn default() -> Self {
        Self(PanelId::all().iter().copied().collect())
    }
}

impl VisiblePanels {
    pub fn contains(&self, id: PanelId) -> bool {
        self.0.contains(&id)
    }
}

#[derive(Copy, Clone, Debug)]
pub enum ConsoleLevel {
    Info,
    Warn,
    Error,
}

#[derive(Clone, Debug)]
pub struct ConsoleLine {
    pub level: ConsoleLevel,
    pub msg: String,
    pub time: u64,
}

impl ConsoleLine {
    pub fn level_str(&self) -> &'static str {
        match self.level {
            ConsoleLevel::Info => "INFO",
            ConsoleLevel::Warn => "WARN",
            ConsoleLevel::Error => "ERR ",
        }
    }

    pub fn level_color(&self) -> egui::Color32 {
        match self.level {
            ConsoleLevel::Info => egui::Color32::from_rgb(180, 200, 220),
            ConsoleLevel::Warn => egui::Color32::from_rgb(220, 200, 100),
            ConsoleLevel::Error => egui::Color32::from_rgb(220, 100, 100),
        }
    }
}
