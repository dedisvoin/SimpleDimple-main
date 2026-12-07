use super::{Decal, DecalAssets};
use crate::config::DECAL_HEIGHT;
use crate::scene::BoardLayout;
use bevy::prelude::*;

/// Создаёт декаль номер `number` в клетке `cell`, повёрнутую вокруг
/// вертикальной оси на угол `angle` (радианы).
///
/// Меш и материал не создаются заново: декаль получает ссылки на общие
/// ресурсы из `DecalAssets`.
pub fn spawn_decal(
    commands: &mut Commands,
    assets: &DecalAssets,
    board: &BoardLayout,
    cell: IVec2,
    number: u32,
    angle: f32,
) -> Entity {
    let mut position = board.to_world(cell.as_vec2());
    position.y = DECAL_HEIGHT;
    let rotation = Quat::from_rotation_y(angle);
    commands
        .spawn((
            Decal { cell, number },
            Mesh3d(assets.mesh.clone()),
            MeshMaterial3d(assets.material.clone()),
            Transform::from_translation(position).with_rotation(rotation),
        ))
        .id()
}
