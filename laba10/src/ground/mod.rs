//! Основание: материал Фонга с текстурой/без текстуры и переключение.

use std::fs;

use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::math::Affine2;
use bevy::prelude::*;

use crate::config::{
    CELL_SIZE, GROUND_MATERIAL_FILE, GROUND_TEXTURE_FILE, GROUND_TEXTURE_REPEAT, NOISE_TEXTURE_FILE,
};
use crate::game::CurrentLevel;
use crate::materials::{
    PhongMaterial, PhongMaterialWithTexture, SceneMaterial, TextureCache, parse_phong_material,
};
use crate::schedule::GameSet;

#[derive(Component)]
pub struct Ground;

/// Выбор текстуры основания: песок, шум или без текстуры.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GroundTexture {
    #[default]
    Sand,
    Noise,
    NoneTex,
}

impl GroundTexture {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sand => "Песок",
            Self::Noise => "Шум",
            Self::NoneTex => "Без текстуры",
        }
    }
}

#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TextureFilter {
    Point,
    Bilinear,
    Trilinear,
    #[default]
    Anisotropic,
}

impl TextureFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::Point => "Точечная",
            Self::Bilinear => "Билинейная",
            Self::Trilinear => "Трилинейная",
            Self::Anisotropic => "Анизотропная",
        }
    }

    pub fn sampler(self) -> ImageSamplerDescriptor {
        use ImageFilterMode::{Linear, Nearest};
        let (filter, mipmap, use_mipmaps, anisotropy) = match self {
            Self::Point => (Nearest, Nearest, false, 1),
            Self::Bilinear => (Linear, Nearest, false, 1),
            Self::Trilinear => (Linear, Linear, true, 1),
            Self::Anisotropic => (Linear, Linear, true, 16),
        };
        let mut sampler = ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter: mipmap,
            anisotropy_clamp: anisotropy,
            ..default()
        };
        if !use_mipmaps {
            sampler.lod_max_clamp = 0.0;
        }
        sampler
    }
}

#[derive(Component, Default)]
struct GroundTextures {
    sand: Option<Handle<Image>>,
    noise: Option<Handle<Image>>,
}

impl GroundTextures {
    fn get(&self, texture: GroundTexture) -> Option<&Handle<Image>> {
        match texture {
            GroundTexture::Sand => self.sand.as_ref(),
            GroundTexture::Noise => self.noise.as_ref(),
            GroundTexture::NoneTex => None,
        }
    }
}

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_ground)
            .add_systems(Update, read_ground_keys.in_set(GameSet::Input))
            .add_systems(Update, apply_ground_texture.in_set(GameSet::Render));
    }
}

fn spawn_ground(
    mut commands: Commands,
    level: Res<CurrentLevel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let filter = TextureFilter::default();
    let phong = fs::read_to_string(GROUND_MATERIAL_FILE)
        .ok()
        .and_then(|text| parse_phong_material(&text).ok())
        .unwrap_or_else(|| {
            eprintln!("Основание: не удалось прочитать {GROUND_MATERIAL_FILE}, используются значения по умолчанию");
            PhongMaterial::default()
        });

    let description = PhongMaterialWithTexture {
        phong: phong.clone(),
        texture: GROUND_TEXTURE_FILE.to_string(),
    };
    let mut cache = TextureCache::new(&mut images, filter.sampler());
    let mut material = description.build(&mut cache).unwrap_or_else(|error| {
        eprintln!("Основание: {error}");
        phong.to_standard()
    });
    material.uv_transform = Affine2::from_scale(Vec2::splat(GROUND_TEXTURE_REPEAT));

    let textures = GroundTextures {
        sand: material.base_color_texture.clone(),
        noise: cache
            .load(NOISE_TEXTURE_FILE)
            .map_err(|error| eprintln!("Основание: {error}"))
            .ok(),
    };
    let choice = GroundTexture::default();

    let size = Vec2::new(
        level.0.width() as f32 * CELL_SIZE,
        level.0.height() as f32 * CELL_SIZE,
    );
    commands.spawn((
        Ground,
        choice,
        filter,
        textures,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(size.x, size.y))),
        MeshMaterial3d(materials.add(material)),
        Transform::from_xyz(0.0, -0.01, 0.0),
    ));
}

fn read_ground_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut ground: Query<(&mut GroundTexture, &mut TextureFilter), With<Ground>>,
) {
    for (mut texture, mut filter) in &mut ground {
        if keys.just_pressed(KeyCode::KeyT) {
            *texture = match *texture {
                GroundTexture::Sand => GroundTexture::Noise,
                GroundTexture::Noise => GroundTexture::NoneTex,
                GroundTexture::NoneTex => GroundTexture::Sand,
            };
        }
        let selected = if keys.just_pressed(KeyCode::Digit1) {
            Some(TextureFilter::Point)
        } else if keys.just_pressed(KeyCode::Digit2) {
            Some(TextureFilter::Bilinear)
        } else if keys.just_pressed(KeyCode::Digit3) {
            Some(TextureFilter::Trilinear)
        } else if keys.just_pressed(KeyCode::Digit4) {
            Some(TextureFilter::Anisotropic)
        } else {
            None
        };
        if let Some(selected) = selected {
            *filter = selected;
        }
    }
}

#[allow(clippy::type_complexity)]
fn apply_ground_texture(
    ground: Query<
        (
            &TextureFilter,
            &GroundTexture,
            &GroundTextures,
            &MeshMaterial3d<StandardMaterial>,
        ),
        Or<(Changed<TextureFilter>, Changed<GroundTexture>)>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    for (filter, choice, textures, material_handle) in &ground {
        let selected = textures.get(*choice).cloned();
        if let Some(mut image) = selected.as_ref().and_then(|handle| images.get_mut(handle)) {
            image.sampler = ImageSampler::Descriptor(filter.sampler());
        }
        if let Some(mut material) = materials.get_mut(&material_handle.0) {
            material.base_color_texture = selected;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sampler_modes() {
        assert_eq!(TextureFilter::Point.sampler().lod_max_clamp, 0.0);
        assert_eq!(TextureFilter::Bilinear.sampler().lod_max_clamp, 0.0);
        assert_eq!(TextureFilter::Trilinear.sampler().anisotropy_clamp, 1);
        assert_eq!(TextureFilter::Anisotropic.sampler().anisotropy_clamp, 16);
    }
}
