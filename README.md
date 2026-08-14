# BevyStudio

> A Unity/Godot-style editor for the [Bevy engine](https://bevyengine.org) —
> built on top of Bevy as a separate crate (no fork required).
> Windows + Linux.

[![Build](https://github.com/salom600/BevyStudio/actions/workflows/ci.yml/badge.svg)](https://github.com/salom600/BevyStudio/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE-MIT)

Bevy is a fantastic engine, but it doesn't ship with an editor. **BevyStudio**
fills that gap: a dockable, Unity/Godot-style editor that runs on top of your
Bevy app, exposing the scene graph, component editing, the 3D viewport, a
console, and an asset browser — all via `egui`.

## Why not fork Bevy?

The Bevy ecosystem (plugins, assets, learning materials) all depend on
crates.io Bevy. Forking Bevy would break that compatibility. The standard
practice — used by the official `bevy_editor` effort and every community
editor — is to build the editor as a separate crate that depends on Bevy
via crates.io. BevyStudio does exactly that, extending Bevy via plugins
and resources.

## Features (v0.1.0)

- **Menu bar** — File (New/Open/Save/Save As/Exit), Edit, View (panel
  visibility toggles), Entity (spawn primitives + lights + camera), Help
- **Scene Hierarchy panel** — tree view of every entity, click to select,
  right-click to delete
- **Inspector panel** — read-only display of selected entity's Transform,
  Name, and light components (v0.2 will add full reflection-based editing
  via `bevy_inspector_egui`'s `WorldInspector`)
- **3D Viewport** — Bevy's `Camera3d` renders into the central panel
- **Console panel** — captures log output with color-coded levels
- **Asset browser** — walks the `assets/` directory as a tree
- **Scene save/load** — RON format; saves Name + Transform + Light + Camera

## Project Layout

```
bevystudio/
├── Cargo.toml              # workspace manifest
├── crates/
│   ├── bevy-studio-core/   # EditorPlugin, EditorState, Selection, scene IO
│   ├── bevy-studio-panels/ # menu bar, hierarchy, inspector, viewport, console, assets
│   └── bevy-studio-app/    # binary — wires everything together + seeds demo scene
├── vendor/bevy/            # vendored Bevy source for reference reading (gitignored)
├── .github/workflows/ci.yml # Windows + Linux CI with release-on-tag
└── README.md
```

## Build

### Prerequisites

- **Rust** stable (1.86+ due to Bevy 0.19's MSRV) — https://rustup.rs
- **Linux**: `apt install libx11-dev libxkbcommon-dev libwayland-dev libasound2-dev libudev-dev libxcb1-dev libxrandr-dev libxi-dev libgl1-mesa-dev libegl-dev libxcb-randr0-dev libxcb-xinput-dev libxcb-xkb-dev libxcb-shape0-dev libxcb-icccm4-dev libxcb-keysyms1-dev libx11-xcb-dev libxcursor-dev libxinerama-dev`
- **Windows**: Visual Studio Build Tools 2022 (MSVC)

### Compile

```bash
cargo build --release -p bevy-studio-app
# Binary: target/release/bevystudio (Linux) or target/release/bevystudio.exe (Windows)
```

### Run the editor

```bash
cargo run --release -p bevy-studio-app
```

The editor opens a 1600×900 window with a seeded demo scene (ground plane +
two cubes + directional light + camera). Use the **Entity** menu to spawn
more primitives, the **Hierarchy** panel to select entities, and the
**Inspector** panel to view their components.

## Tech Stack

| Crate | Version | Purpose |
|---|---|---|
| `bevy` | 0.19 | The engine |
| `bevy_egui` | 0.40 | egui integration for Bevy |
| `bevy_inspector_egui` | 0.37 | Reflection-based component inspection (used in v0.2) |
| `egui` | 0.34 | Immediate-mode UI |
| `ron` | 0.8 | Scene file serialization |

> **Note on version pinning:** `bevy_egui` is pinned to `=0.40` because
> `bevy_egui 0.41` pulls in `egui 0.35`, which is incompatible with
> `bevy_inspector_egui 0.37` (which depends on `egui 0.34`). Once
> `bevy_inspector_egui` releases a version compatible with `egui 0.35`,
> we can unpin.

## Architecture

### Editor state

`bevy_studio_core::EditorState` is the singleton resource holding all
editor-wide state: which entity is selected, which panels are visible, the
current scene file path, console log lines, etc. Every panel reads from
and writes to this resource.

### Selection

When the user clicks an entity in the Hierarchy, `EditorState::selection`
is updated and the `Selection` resource mirrors it. A sync system in
`PostUpdate` adds/removes a `Selected` marker component on the entity so
the viewport can draw a highlight gizmo.

### Scene IO

`save_scene` walks every entity with a `Transform` and serializes its
`Name`, `Transform`, `DirectionalLight` / `PointLight`, and `Camera3d`
components to a RON file. `load_scene` deserializes and spawns. The
format is intentionally minimal — v0.2 will switch to Bevy's full
`DynamicScene` reflection-based serialization once that API stabilizes
in Bevy 0.20+.

### Menu actions

The menu bar's egui closure can't mutate the world directly (it runs
inside a regular Bevy system with non-exclusive params). Instead, it
queues actions into a `PendingActions` resource, which an exclusive
`apply_pending_actions` system drains each frame. This pattern keeps
the egui code simple while still allowing the menu to spawn entities,
save scenes, etc.

## Roadmap

### v0.2 — Reflection-based inspector
- Switch Inspector panel from read-only to full `bevy_inspector_egui`'s
  `WorldInspector` (auto-generates UIs for any `Reflect` component)
- Add/remove components from the Inspector
- Edit Transform via draggable numeric fields

### v0.3 — Viewport interaction
- Click-to-select entities in the 3D viewport (raycasting)
- Translate / rotate / scale gizmos on the selected entity
- Orbit camera (right-drag to orbit, scroll to zoom, middle-drag to pan)
- Grid rendering in the viewport

### v0.4 — Asset pipeline
- Real asset browser with thumbnails
- Drag-and-drop assets into the viewport to spawn
- Material editor
- Hot-reload of changed assets

### v0.5 — Scene prefabs + undo
- Prefab system (save entity hierarchies as reusable templates)
- Undo / redo stack
- Multi-entity selection
- Copy / paste

## License

Dual-licensed under MIT or Apache-2.0, at your option.
