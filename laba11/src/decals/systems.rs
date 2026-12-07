use super::{Decal, DecalAssets, spawn_decal};
use crate::config::{
    DECAL_DEPTH_BIAS, DECAL_MATERIAL_FILE, DECAL_MESH_FILE, DECAL_TEXTURE_FILE, MAX_DECALS,
    TEST_DECAL_CELL,
};
use crate::game::CurrentLevel;
use crate::ground::TextureFilter;
use crate::loading::obj::load_mesh;
use crate::materials::{
    PhongMaterialWithTexture, SceneMaterial, TextureCache, parse_phong_material,
};
use crate::scene::BoardLayout;
use bevy::prelude::*;
use std::fs;

/// Режимы вывода декалей, переключаемые клавишами B и O.
#[derive(Resource, Debug, Clone, Copy)]
pub struct DecalModes {
    pub blending: bool,
    pub depth_bias: bool,
}

impl Default for DecalModes {
    fn default() -> Self {
        Self {
            blending: true,
            depth_bias: true,
        }
    }
}

/// Загружает меш и создаёт материал декали.
///
/// Материал — материал Фонга с текстурой из лабораторной работы №10,
/// дополненный двумя режимами вывода:
/// - цветовое наложение (`AlphaMode::Blend`): цвет декали смешивается
///   с цветом основания с весом, равным альфе текстуры;
/// - смещение глубины (`depth_bias`): декаль проходит тест глубины,
///   хотя лежит в одной плоскости с основанием.
fn load_decal(images: &mut Assets<Image>) -> Result<(Mesh, StandardMaterial), String> {
    let mesh = load_mesh(DECAL_MESH_FILE)?;
    let description = PhongMaterialWithTexture {
        phong: parse_phong_material(
            &fs::read_to_string(DECAL_MATERIAL_FILE)
                .map_err(|error| format!("{}: {error}", DECAL_MATERIAL_FILE))?,
        )
        .map_err(|error| format!("{}: {error}", DECAL_MATERIAL_FILE))?,
        texture: DECAL_TEXTURE_FILE.to_string(),
    };
    let mut textures = TextureCache::new(images, TextureFilter::default().sampler());
    let mut material = description.build(&mut textures)?;
    material.alpha_mode = AlphaMode::Blend;
    material.depth_bias = DECAL_DEPTH_BIAS;
    Ok((mesh, material))
}

/// Стартовая система — аналог статического метода `Decal::init`:
/// один раз загружает меш, текстуру и материал декали и сохраняет
/// ссылки на них в ресурсе `DecalAssets`.
///
/// Если данные не загрузились, ресурс не создаётся: игра продолжается
/// без декалей, а системы декалей не выполняются.
pub fn init_decals(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    match load_decal(&mut images) {
        Ok((mesh, material)) => {
            commands.insert_resource(DecalAssets {
                mesh: meshes.add(mesh),
                material: materials.add(material),
            });
            println!("Декали: меш, материал и текстура загружены");
        }
        Err(error) => eprintln!("Декали: {error}"),
    }
}

/// Стартовая система: проверочная декаль в заданной клетке, не связанная
/// с логикой игры (шаг 3 методических указаний).
pub fn spawn_test_decal(
    mut commands: Commands,
    assets: Option<Res<DecalAssets>>,
    level: Res<CurrentLevel>,
) {
    if let (Some((x, y)), Some(assets)) = (TEST_DECAL_CELL, assets) {
        let board = BoardLayout::new(level.0.width(), level.0.height());
        spawn_decal(&mut commands, &assets, &board, IVec2::new(x, y), 0, 0.0);
    }
}

/// Переключает цветовое наложение (B) и смещение глубины (O).
pub fn toggle_decal_modes(
    keys: Res<ButtonInput<KeyCode>>,
    assets: Option<Res<DecalAssets>>,
    mut modes: ResMut<DecalModes>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut changed = false;
    if keys.just_pressed(KeyCode::KeyB) {
        modes.blending = !modes.blending;
        changed = true;
    }
    if keys.just_pressed(KeyCode::KeyO) {
        modes.depth_bias = !modes.depth_bias;
        changed = true;
    }
    if !changed {
        return;
    }
    let Some(assets) = assets else { return };
    if let Some(mut material) = materials.get_mut(&assets.material) {
        material.alpha_mode = if modes.blending {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        };
        material.depth_bias = if modes.depth_bias {
            DECAL_DEPTH_BIAS
        } else {
            0.0
        };
    }
}

/// Создаёт декали в клетках, где взорвались бомбы.
pub fn add_blast_decals(
    mut explosions: MessageReader<crate::bomb::BombExploded>,
    mut commands: Commands,
    assets: Option<Res<DecalAssets>>,
    level: Res<CurrentLevel>,
    decals: Query<(Entity, &Decal)>,
) {
    let Some(assets) = assets else {
        // Consume messages even when decal assets failed to load.
        explosions.read().for_each(drop);
        return;
    };
    let mut existing: Vec<(Entity, Decal)> = decals.iter().map(|(e, d)| (e, *d)).collect();
    existing.sort_by_key(|(_, decal)| decal.number);
    let mut next = existing
        .last()
        .map_or(0, |(_, decal)| decal.number.saturating_add(1));
    let board = BoardLayout::new(level.0.width(), level.0.height());
    let mut added = 0;
    for explosion in explosions.read() {
        let angle = rand::random_range(0.0..std::f32::consts::TAU);
        spawn_decal(&mut commands, &assets, &board, explosion.cell, next, angle);
        next = next.saturating_add(1);
        added += 1;
    }
    let excess = (existing.len() + added).saturating_sub(MAX_DECALS);
    for (entity, _) in existing.into_iter().take(excess) {
        commands.entity(entity).despawn();
    }
}
