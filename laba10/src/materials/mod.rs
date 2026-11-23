//! Система материалов: общий интерфейс и описания материалов из JSON.

pub mod phong;
pub mod textured;
pub mod textures;

pub use phong::{PhongMaterial, parse_phong_material};
pub use textured::PhongMaterialWithTexture;
pub use textures::TextureCache;

use bevy::prelude::StandardMaterial;
use serde::Deserialize;

/// Общий интерфейс всех материалов.
pub trait SceneMaterial {
    /// «Применение» материала: создание материала движка с параметрами
    /// этого материала. Текстуры загружаются через `textures`.
    fn build(&self, textures: &mut TextureCache) -> Result<StandardMaterial, String>;
}

/// Материал в JSON-файле. Поле `"type"` определяет вариант:
/// `"PhongMaterial"` — без текстуры, `"PhongMaterialWithTexture"` —
/// с текстурой из поля `"texture"`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type")]
pub enum MaterialDescription {
    PhongMaterial(PhongMaterial),
    PhongMaterialWithTexture(PhongMaterialWithTexture),
}

impl MaterialDescription {
    /// Материал через общий интерфейс.
    pub fn as_material(&self) -> &dyn SceneMaterial {
        match self {
            MaterialDescription::PhongMaterial(material) => material,
            MaterialDescription::PhongMaterialWithTexture(material) => material,
        }
    }
}
