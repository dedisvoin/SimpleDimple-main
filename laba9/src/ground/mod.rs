//! Фича основания: текстуры, UV-повторение и четыре режима фильтрации.

use bevy::math::Affine2;

use crate::{
    config::{CELL_SIZE, GROUND_TEXTURE_FILE, GROUND_TEXTURE_REPEAT, NOISE_TEXTURE_FILE},
    game::CurrentLevel,
    loading::texture::load_texture,
    schedule::GameSet,
};
use bevy::{
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};

#[derive(Component)]
pub struct Ground;
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GroundTexture {
    #[default]
    Sand,
    Noise,
}
impl GroundTexture {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sand => "Песок",
            Self::Noise => "Шум",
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
    let mut load = |path| match load_texture(path, filter.sampler()) {
        Ok(image) => Some(images.add(image)),
        Err(error) => {
            eprintln!("Основание: {error}");
            None
        }
    };
    let textures = GroundTextures {
        sand: load(GROUND_TEXTURE_FILE),
        noise: load(NOISE_TEXTURE_FILE),
    };
    let texture = GroundTexture::default();
    let material = StandardMaterial {
        base_color: Color::srgb(0.9, 0.9, 0.9),
        base_color_texture: textures.get(texture).cloned(),
        uv_transform: Affine2::from_scale(Vec2::splat(GROUND_TEXTURE_REPEAT)),
        metallic: 0.0,
        perceptual_roughness: 1.0,
        reflectance: 0.2,
        ..default()
    };
    let size = Vec2::new(
        level.0.width() as f32 * CELL_SIZE,
        level.0.height() as f32 * CELL_SIZE,
    );
    commands.spawn((
        Ground,
        texture,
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
                GroundTexture::Noise => GroundTexture::Sand,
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
