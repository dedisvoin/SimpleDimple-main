use bevy::prelude::*;

use crate::config::BLAST_RADIUS;
use crate::game::CurrentLevel;
use crate::loading::{Appearance, ObjectKind};
use crate::logic::Cell;
use crate::scene::{BoardLayout, CellEntities, GameObject, Player};

use super::{Bomb, BombExploded, PlaceBomb, Target, blast};

/// Система установки бомбы в клетку игрока.
pub fn place_bomb(
    mut requests: MessageReader<PlaceBomb>,
    mut commands: Commands,
    mut level: ResMut<CurrentLevel>,
    player: Query<&GameObject, With<Player>>,
    bombs: Query<(), With<Bomb>>,
) {
    // Все сообщения кадра считываются.
    if requests.read().count() == 0 {
        return;
    }
    if level.0.has_bomb() || !bombs.is_empty() {
        return;
    }
    let Ok(player_obj) = player.single() else {
        return;
    };
    if player_obj.is_moving() || !level.0.player_alive() {
        return;
    }
    let cell = level.0.player();
    let layout = BoardLayout::new(level.0.width(), level.0.height());
    spawn_bomb(&mut commands, layout, cell);
    level.0.set_bomb(cell, true);
}

/// Создаёт сущность бомбы в клетке `cell`.
pub fn spawn_bomb(commands: &mut Commands, layout: BoardLayout, cell: IVec2) -> Entity {
    let mut obj = crate::scene::create_static_object(layout, cell);
    obj.set_position(cell);
    commands
        .spawn((
            Bomb::default(),
            obj,
            Transform::from_translation(layout.to_world(cell.as_vec2())),
        ))
        .id()
}

/// Система вывода: добавляет меш и материал бомбам, созданным в этом кадре.
pub fn show_new_bombs(
    mut commands: Commands,
    appearance: Option<Res<Appearance>>,
    bombs: Query<Entity, Added<Bomb>>,
) {
    let Some(appearance) = appearance else { return };
    for bomb in &bombs {
        if let (Some(mesh), Some(material)) = (
            appearance.meshes.get(&ObjectKind::Bomb),
            appearance.materials.get(&ObjectKind::Bomb),
        ) {
            commands
                .entity(bomb)
                .insert((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone())));
        } else {
            eprintln!("Бомба: вид объекта Bomb не описан в JSON-файле");
        }
    }
}

/// Система взрыва: уменьшает время до взрыва и уничтожает объекты.
#[allow(clippy::too_many_arguments)]
pub fn explode_bombs(
    time: Res<Time>,
    mut commands: Commands,
    mut level: ResMut<CurrentLevel>,
    mut bombs: Query<(Entity, &mut Bomb, &GameObject)>,
    player: Query<(Entity, &GameObject), With<Player>>,
    monsters: Query<(Entity, &GameObject, &crate::monsters::Monster)>,
    mut cell_entities: Option<ResMut<CellEntities>>,
) {
    // Собираем события взрыва, чтобы не конфликтовать с мутациями во время итерации.
    let mut explosions: Vec<(Entity, IVec2, Vec<IVec2>)> = Vec::new();
    for (bomb_entity, mut bomb, bomb_obj) in &mut bombs {
        if !bomb.timer.tick(time.delta()).is_finished() {
            continue;
        }
        let center = bomb_obj.position();
        let target_at = |cell: IVec2| -> Option<Target> {
            if level.0.player_alive() && level.0.player() == cell {
                return Some(Target::Fragile);
            }
            if level.0.monster_at(cell) {
                return Some(Target::Fragile);
            }
            match level.0.cell(cell) {
                Cell::Light => Some(Target::Fragile),
                Cell::Heavy | Cell::Border => Some(Target::Solid),
                Cell::Empty => None,
            }
        };
        let hits = blast(center, BLAST_RADIUS, target_at);
        explosions.push((bomb_entity, center, hits));
    }

    for (bomb_entity, center, hits) in explosions {
        level.0.set_bomb(center, false);

        if level.0.player_alive() && hits.contains(&level.0.player()) {
            level.0.kill_player();
            for (e, _) in &player {
                commands.entity(e).despawn();
            }
            println!("Игрок погиб: попал под взрыв бомбы");
        }

        for (e, obj, _) in &monsters {
            let c = obj.position();
            if hits.contains(&c) {
                level.0.remove_monster_at(c);
                commands.entity(e).despawn();
            }
        }

        for cell in &hits {
            if level.0.cell(*cell) == Cell::Light {
                level.0.clear_cell(*cell);
                if let Some(ref mut ce) = cell_entities
                    && let Some(entity) = ce.remove(*cell)
                {
                    commands.entity(entity).despawn();
                }
            }
        }

        commands.entity(bomb_entity).despawn();
        commands.write_message(BombExploded { cell: center });
        println!("Взрыв в клетке {}: поражено клеток: {}", center, hits.len());
    }
}
