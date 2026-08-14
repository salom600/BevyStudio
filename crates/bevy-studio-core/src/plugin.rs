//! The editor's main Bevy plugin. Wires up state resources, selection sync,
//! and console log capture.

use crate::selection::{sync_selection_marker, Selection};
use crate::state::{EditorState, VisiblePanels};
use bevy::prelude::*;

/// Add this plugin to your Bevy app to enable the editor.
///
/// ```ignore
/// App::new()
///     .add_plugins(DefaultPlugins)
///     .add_plugins(EditorPlugin)
///     .run();
/// ```
pub struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EditorState>();
        app.init_resource::<VisiblePanels>();
        app.init_resource::<Selection>();
        app.add_systems(PostUpdate, sync_selection_marker);
    }
}
