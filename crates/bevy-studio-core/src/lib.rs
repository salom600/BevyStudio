//! bevy-studio-core — the foundation of BevyStudio.
//!
//! Provides:
//! - [`EditorPlugin`] — the main Bevy plugin that wires everything together
//! - [`EditorState`] — shared state resource (selected entity, panel visibility, etc.)
//! - [`Selection`] — what entity is currently selected in the hierarchy/viewport
//! - scene save/load — serialize the world to RON
//!
//! All panels in `bevy-studio-panels` read from / write to [`EditorState`].

pub mod plugin;
pub mod selection;
pub mod state;
pub mod scene_io;

pub use plugin::EditorPlugin;
pub use selection::Selection;
pub use state::{EditorState, PanelId};
pub use scene_io::{save_scene, load_scene};
