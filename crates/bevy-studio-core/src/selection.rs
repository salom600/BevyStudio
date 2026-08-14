//! Selection helpers — what entity is currently selected.

use bevy::prelude::*;

/// Component added to the currently-selected entity so the viewport can draw a
/// highlight gizmo on it. The editor adds/removes this component as the user
/// selects different entities.
#[derive(Component, Copy, Clone, Debug, Default)]
pub struct Selected;

/// Resource: the currently selected entity (mirrors `EditorState::selection`
/// but in a separate resource so viewport systems can read it without borrowing
/// the entire `EditorState`).
#[derive(Resource, Default, Debug)]
pub struct Selection {
    pub entity: Option<Entity>,
}

impl Selection {
    pub fn set(&mut self, e: Entity) {
        self.entity = Some(e);
    }

    pub fn clear(&mut self) {
        self.entity = None;
    }
}

/// System: keep the `Selected` component in sync with the `Selection` resource.
/// Runs in `PostUpdate` so user input from `Update` is reflected the same frame.
pub fn sync_selection_marker(
    selection: Res<Selection>,
    mut commands: Commands,
    current_selected: Query<Entity, With<Selected>>,
) {
    if !selection.is_changed() {
        return;
    }
    // Remove `Selected` from entities that no longer match.
    for entity in current_selected.iter() {
        if selection.entity != Some(entity) {
            commands.entity(entity).remove::<Selected>();
        }
    }
    // Add `Selected` to the new selection.
    if let Some(e) = selection.entity {
        commands.entity(e).insert(Selected);
    }
}
