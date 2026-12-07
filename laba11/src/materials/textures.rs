//! Загрузка и кэширование текстур для материалов.

use std::collections::HashMap;

use bevy::image::ImageSamplerDescriptor;
use bevy::prelude::{Assets, Handle, Image};

use crate::loading::texture::load_texture;

/// Кэш текстур: один файл загружается один раз и переиспользуется.
pub struct TextureCache<'a> {
    images: &'a mut Assets<Image>,
    sampler: ImageSamplerDescriptor,
    loaded: HashMap<String, Handle<Image>>,
}

impl<'a> TextureCache<'a> {
    pub fn new(images: &'a mut Assets<Image>, sampler: ImageSamplerDescriptor) -> Self {
        Self {
            images,
            sampler,
            loaded: HashMap::new(),
        }
    }

    pub fn load(&mut self, path: &str) -> Result<Handle<Image>, String> {
        if let Some(handle) = self.loaded.get(path) {
            return Ok(handle.clone());
        }
        let handle = self.images.add(load_texture(path, self.sampler.clone())?);
        self.loaded.insert(path.to_string(), handle.clone());
        Ok(handle)
    }

    pub fn len(&self) -> usize {
        self.loaded.len()
    }
}
