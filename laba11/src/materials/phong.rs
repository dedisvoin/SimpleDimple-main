//! Материал Фонга без текстуры.

use bevy::prelude::*;
use serde::Deserialize;

use super::{SceneMaterial, TextureCache};

/// Параметры материала по модели Фонга.
///
/// Фоновая составляющая (`ambient`) в файле допускается, но не
/// используется: фоновый свет в Bevy задаётся для всей сцены.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct PhongMaterial {
    /// Диффузная составляющая (r, g, b, a).
    pub diffuse: [f32; 4],
    /// Зеркальная составляющая (r, g, b, a).
    pub specular: [f32; 4],
    /// Самосвечение (r, g, b, a).
    pub emission: [f32; 4],
    /// Степень отполированности.
    pub shininess: f32,
}

impl Default for PhongMaterial {
    fn default() -> Self {
        Self {
            diffuse: [1.0, 1.0, 1.0, 1.0],
            specular: [0.0, 0.0, 0.0, 1.0],
            emission: [0.0, 0.0, 0.0, 1.0],
            shininess: 64.0,
        }
    }
}

impl PhongMaterial {
    fn roughness(&self) -> f32 {
        (2.0 / (self.shininess.max(0.0) + 2.0)).sqrt().max(0.089)
    }

    pub fn to_standard(&self) -> StandardMaterial {
        let [r, g, b, a] = self.diffuse;
        let [sr, sg, sb, _] = self.specular;
        let [er, eg, eb, _] = self.emission;
        StandardMaterial {
            base_color: Color::srgba(r, g, b, a),
            reflectance: ((sr + sg + sb) / 3.0).clamp(0.0, 1.0),
            perceptual_roughness: self.roughness(),
            metallic: 0.0,
            emissive: LinearRgba::rgb(er, eg, eb),
            ..default()
        }
    }
}

impl SceneMaterial for PhongMaterial {
    /// Материал без текстуры: только параметры Фонга.
    fn build(&self, _textures: &mut TextureCache) -> Result<StandardMaterial, String> {
        Ok(self.to_standard())
    }
}

/// Читает материал Фонга из текстового файла формата `ключ: r g b a`.
pub fn parse_phong_material(text: &str) -> Result<PhongMaterial, String> {
    let mut material = PhongMaterial::default();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(key) = parts.next() else {
            continue;
        };
        let values = parts
            .map(str::parse::<f32>)
            .collect::<Result<Vec<f32>, _>>()
            .map_err(|error| format!("строка {}: {error}", index + 1))?;
        match (key, values.as_slice()) {
            ("diffuse:", &[r, g, b, a]) => material.diffuse = [r, g, b, a],
            ("specular:", &[r, g, b, a]) => material.specular = [r, g, b, a],
            ("emission:", &[r, g, b, a]) => material.emission = [r, g, b, a],
            ("shininess:", &[s]) => material.shininess = s,
            // Фоновая составляющая задаётся для всей сцены.
            ("ambient:", &[_, _, _, _]) => {}
            _ => return Err(format!("строка {}: неверная строка «{line}»", index + 1)),
        }
    }
    Ok(material)
}

#[cfg(test)]
mod tests {
    use super::{PhongMaterial, parse_phong_material};

    #[test]
    fn reads_phong_parameters_and_ignores_ambient() {
        let text = "diffuse: 0.6 0.6 0.6 1.0\nambient: 0.35 0.35 0.35 1.0\n\
                    specular: 0.0 0.0 0.0 1.0\nshininess: 64.0\n";
        let material = parse_phong_material(text).unwrap();

        assert_eq!(material.diffuse, [0.6, 0.6, 0.6, 1.0]);
        assert_eq!(material.specular, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(material.shininess, 64.0);
        assert_eq!(material.emission, PhongMaterial::default().emission);
    }

    #[test]
    fn reports_bad_line_number() {
        let error = parse_phong_material("diffuse: 1 2 3 4\nshininess: bad").unwrap_err();
        assert!(error.contains("строка 2"), "unexpected error: {error}");
    }
}
