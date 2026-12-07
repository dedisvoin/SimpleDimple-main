//! Загрузка внешнего вида объектов: меши и материалы по JSON-описанию.

use std::{collections::HashMap, fs};

use bevy::image::ImageSamplerDescriptor;
use bevy::prelude::*;
use serde::Deserialize;

use crate::materials::{MaterialDescription, TextureCache};

use super::obj::load_mesh;

/// Вид объекта в JSON-файле: ключ, по которому находятся меш и материал.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum ObjectKind {
    LightObject,
    HeavyObject,
    BorderObject,
    Player,
    Bomb,
    Monster,
}

/// Описание внешнего вида одного вида объектов.
#[derive(Debug, Clone, Deserialize)]
pub struct ObjectDescription {
    /// Путь к файлу меша.
    pub mesh: String,
    /// Материал объекта.
    pub material: MaterialDescription,
}

/// Внешний вид всех видов объектов: меш и материал для каждого вида.
#[derive(Resource, Debug, Default)]
pub struct Appearance {
    pub meshes: HashMap<ObjectKind, Handle<Mesh>>,
    pub materials: HashMap<ObjectKind, Handle<StandardMaterial>>,
}

/// Читает JSON-файл, загружает меши и текстуры и создаёт материалы.
pub fn load_appearance(
    path: &str,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    sampler: ImageSamplerDescriptor,
) -> Result<Appearance, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let descriptions: HashMap<ObjectKind, ObjectDescription> =
        serde_json::from_str(&text).map_err(|error| format!("{path}: {error}"))?;

    let mut appearance = Appearance::default();
    let mut textures = TextureCache::new(images, sampler);
    let mut loaded: HashMap<String, Handle<Mesh>> = HashMap::new();

    for (kind, description) in descriptions {
        let mesh = match loaded.get(&description.mesh) {
            Some(mesh) => mesh.clone(),
            None => {
                let mesh = meshes.add(load_mesh(&description.mesh)?);
                loaded.insert(description.mesh, mesh.clone());
                mesh
            }
        };
        let material = description
            .material
            .as_material()
            .build(&mut textures)
            .map_err(|error| format!("{path}, {kind:?}: {error}"))?;
        appearance.meshes.insert(kind, mesh);
        appearance.materials.insert(kind, materials.add(material));
    }
    println!(
        "Описано видов объектов: {}, загружено мешей: {}, текстур: {}",
        appearance.meshes.len(),
        loaded.len(),
        textures.len()
    );
    Ok(appearance)
}
