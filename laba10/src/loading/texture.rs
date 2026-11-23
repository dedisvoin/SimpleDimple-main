//! Загрузка RGBA-текстур и построение мип-карт в линейном RGB.
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageSampler, ImageSamplerDescriptor},
    prelude::Image,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

pub fn check_size(width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 || !width.is_power_of_two() || !height.is_power_of_two() {
        Err(format!(
            "размер {width}×{height} не является степенью двойки"
        ))
    } else {
        Ok(())
    }
}
fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub fn build_mipmaps(width: u32, height: u32, base: &[u8]) -> (u32, Vec<u8>) {
    let lookup: [f32; 256] = std::array::from_fn(|i| srgb_to_linear(i as f32 / 255.0));
    let (mut w, mut h) = (width as usize, height as usize);
    let mut previous = base.to_vec();
    let mut output = Vec::new();
    let mut levels = 1;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = Vec::with_capacity(nw * nh * 4);
        for y in 0..nh {
            for x in 0..nw {
                let pixels = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| {
                    let offset = ((2 * y + dy).min(h - 1) * w + (2 * x + dx).min(w - 1)) * 4;
                    &previous[offset..offset + 4]
                });
                for channel in 0..4 {
                    let average = pixels
                        .iter()
                        .map(|px| {
                            if channel == 3 {
                                px[channel] as f32 / 255.0
                            } else {
                                lookup[px[channel] as usize]
                            }
                        })
                        .sum::<f32>()
                        / 4.0;
                    let encoded = if channel == 3 {
                        average
                    } else {
                        linear_to_srgb(average)
                    };
                    next.push((encoded * 255.0).round() as u8);
                }
            }
        }
        output.extend_from_slice(&next);
        previous = next;
        (w, h) = (nw, nh);
        levels += 1;
    }
    (levels, output)
}

pub fn load_texture(path: &str, sampler: ImageSamplerDescriptor) -> Result<Image, String> {
    let rgba = image::open(path)
        .map_err(|e| format!("{path}: {e}"))?
        .to_rgba8();
    let (width, height) = rgba.dimensions();
    check_size(width, height).map_err(|e| format!("{path}: {e}"))?;
    let base = rgba.into_raw();
    let (levels, mipmaps) = build_mipmaps(width, height, &base);
    let mut texture = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        base,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    if let Some(data) = texture.data.as_mut() {
        data.extend_from_slice(&mipmaps);
    }
    texture.texture_descriptor.mip_level_count = levels;
    texture.sampler = ImageSampler::Descriptor(sampler);
    println!("Загружена текстура {path}: {width}×{height}, уровней: {levels}");
    Ok(texture)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn size_must_be_power_of_two() {
        assert!(check_size(1024, 1024).is_ok());
        assert!(check_size(256, 64).is_ok());
        assert!(check_size(1000, 1000).is_err());
    }
    #[test]
    fn averages_in_linear_space() {
        let pixels = [
            [0, 0, 0, 255],
            [255, 255, 255, 255],
            [255, 255, 255, 255],
            [0, 0, 0, 255],
        ]
        .concat();
        let (levels, mipmaps) = build_mipmaps(2, 2, &pixels);
        assert_eq!(levels, 2);
        assert_eq!(mipmaps, vec![188, 188, 188, 255]);
    }
    #[test]
    fn chain_ends_at_one_pixel() {
        let (levels, mips) = build_mipmaps(4, 4, &vec![0; 4 * 4 * 4]);
        assert_eq!(levels, 3);
        assert_eq!(mips.len(), (2 * 2 + 1) * 4);
    }
    #[test]
    fn missing_file_is_error() {
        assert!(load_texture("assets/textures/nonexistent.png", Default::default()).is_err());
    }
}
