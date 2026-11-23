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

#[cfg(test)]
mod tests {
    use super::{MaterialDescription, SceneMaterial};

    #[test]
    fn json_type_selects_material_variant() {
        let plain: MaterialDescription = serde_json::from_str(
            r#"{"type":"PhongMaterial","diffuse":[0.0,0.6,0.6,1.0],"shininess":64.0}"#,
        )
        .unwrap();
        let textured: MaterialDescription = serde_json::from_str(
            r#"{"type":"PhongMaterialWithTexture","texture":"assets/textures/light_object.png",
                "diffuse":[1.0,1.0,0.6,1.0]}"#,
        )
        .unwrap();

        assert!(matches!(plain, MaterialDescription::PhongMaterial(_)));
        assert!(matches!(
            textured,
            MaterialDescription::PhongMaterialWithTexture(_)
        ));

        // Оба варианта доступны через один и тот же интерфейс.
        let _: &dyn SceneMaterial = plain.as_material();
        let _: &dyn SceneMaterial = textured.as_material();
    }

    #[test]
    fn unknown_material_type_is_an_error() {
        let error = serde_json::from_str::<MaterialDescription>(r#"{"type":"Unknown"}"#)
            .unwrap_err()
            .to_string();
        assert!(error.contains("line 1 column"), "unexpected error: {error}");
    }
}
