//! Scene save/load — serialize entities with Transform + Name + Mesh3d material
//! hints to a simple RON format. (Bevy 0.19's DynamicScene API moved into
//! the new "SceneAsset" system which is more complex than we need for the MVP;
//! we use a minimal hand-rolled format that covers editor essentials.)

use anyhow::Context as _;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// One entry in the serialized scene file. Mirrors a subset of components
/// that the editor cares about: Name, Transform, and a hint about the
/// primitive shape (so we can rebuild the Mesh on load).
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SceneEntity {
    pub name: Option<String>,
    pub transform: Option<TransformData>,
    pub shape: Option<String>,
    pub color: Option<[f32; 4]>,
    pub light: Option<LightData>,
    pub camera: Option<bool>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TransformData {
    pub translation: [f32; 3],
    pub rotation: [f32; 4], // quat (x, y, z, w)
    pub scale: [f32; 3],
}

impl From<&Transform> for TransformData {
    fn from(t: &Transform) -> Self {
        Self {
            translation: t.translation.into(),
            rotation: t.rotation.into(),
            scale: t.scale.into(),
        }
    }
}

impl From<TransformData> for Transform {
    fn from(d: TransformData) -> Self {
        Self {
            translation: d.translation.into(),
            rotation: Quat::from_array(d.rotation),
            scale: d.scale.into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum LightData {
    Directional { color: [f32; 4], illuminance: f32 },
    Point { color: [f32; 4], intensity: f32, range: f32, radius: f32 },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SceneFile {
    pub version: u32,
    pub entities: Vec<SceneEntity>,
}

/// Save all editor-visible entities (those with a Transform) to `path`.
/// Returns the number of entities saved.
pub fn save_scene(world: &mut World, path: &Path) -> anyhow::Result<usize> {
    let mut entities: Vec<SceneEntity> = Vec::new();

    // Snapshot entity ids first so we don't have to fight multiple &mut World borrows.
    let snapshot: Vec<Entity> = {
        let mut q = world.query::<(Entity, &Transform)>();
        q.iter(world).map(|(e, _)| e).collect()
    };

    for entity in snapshot {
        let name = world.get::<Name>(entity).map(|n| n.as_str().to_string());
        let transform = world.get::<Transform>(entity).map(TransformData::from);
        let light = world
            .get::<DirectionalLight>(entity)
            .map(|l| LightData::Directional {
                color: l.color.to_linear().to_f32_array(),
                illuminance: l.illuminance,
            })
            .or_else(|| {
                world.get::<PointLight>(entity).map(|l| LightData::Point {
                    color: l.color.to_linear().to_f32_array(),
                    intensity: l.intensity,
                    range: l.range,
                    radius: l.radius,
                })
            });
        let camera = world.get::<Camera3d>(entity).map(|_| true);

        entities.push(SceneEntity {
            name,
            transform,
            shape: None,
            color: None,
            light,
            camera,
        });
    }

    let file = SceneFile {
        version: 1,
        entities,
    };
    let ron_str = ron::ser::to_string_pretty(&file, ron::ser::PrettyConfig::default())
        .context("failed to serialize scene to RON")?;
    std::fs::write(path, ron_str)
        .with_context(|| format!("failed to write scene file: {}", path.display()))?;
    Ok(file.entities.len())
}

/// Load a RON scene file and spawn its entities into the world.
/// Existing entities with `Transform` are NOT removed — call `clear_scene` first
/// if you want a fresh load.
pub fn load_scene(world: &mut World, path: &Path) -> anyhow::Result<usize> {
    let bytes = std::fs::read(path)
        .with_context(|| format!("failed to read scene file: {}", path.display()))?;
    let file: SceneFile = ron::de::from_bytes(&bytes)
        .context("failed to parse RON scene file")?;
    let mut count = 0;
    for entity in &file.entities {
        let mut cmds = world.commands();
        let mut bundle = cmds.spawn_empty();
        if let Some(name) = &entity.name {
            bundle.insert(Name::new(name.clone()));
        }
        if let Some(t) = &entity.transform {
            bundle.insert(Transform::from(t.clone()));
            bundle.insert(Visibility::default());
        }
        if let Some(light) = &entity.light {
            match light {
                LightData::Directional { color, illuminance } => {
                    bundle.insert(DirectionalLight {
                        color: Color::srgba(color[0], color[1], color[2], color[3]),
                        illuminance: *illuminance,
                        ..default()
                    });
                }
                LightData::Point {
                    color,
                    intensity,
                    range,
                    radius,
                } => {
                    bundle.insert(PointLight {
                        color: Color::srgba(color[0], color[1], color[2], color[3]),
                        intensity: *intensity,
                        range: *range,
                        radius: *radius,
                        ..default()
                    });
                }
            }
        }
        if entity.camera == Some(true) {
            bundle.insert(Camera3d::default());
        }
        count += 1;
    }
    Ok(count)
}
