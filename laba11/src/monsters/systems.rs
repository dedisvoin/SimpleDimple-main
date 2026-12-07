use super::{Monster, wander::choose_direction};
use crate::{
    config::MONSTER_SPEED,
    game::CurrentLevel,
    scene::{GameObject, Player},
};
use bevy::prelude::*;

/// Монстры занимают клетки по очереди; занятую другим монстром клетку не выбирают.
pub fn move_monsters(
    mut level: ResMut<CurrentLevel>,
    mut monsters: Query<(&mut GameObject, &mut Monster)>,
) {
    for (mut object, mut monster) in &mut monsters {
        if object.is_moving() {
            continue;
        }
        let Some(from) = level.0.monster_position(monster.index) else {
            continue;
        };
        let direction = choose_direction(
            from,
            monster.last_move,
            |to| level.0.cell(to).is_free() && !level.0.monster_at(to) && !level.0.bomb_at(to),
            |count| rand::random_range(0..count),
        );
        if let Some(direction) = direction {
            let to = from + direction.offset();
            level.0.move_monster(monster.index, to);
            object.start_move(direction, MONSTER_SPEED);
            monster.last_move = Some(direction);
        }
    }
}

/// Игрок исчезает при столкновении; остальные системы продолжают работать.
pub fn catch_player(
    mut commands: Commands,
    mut level: ResMut<CurrentLevel>,
    player: Query<Entity, With<Player>>,
) {
    if level.0.player_alive() && level.0.monster_at(level.0.player()) {
        level.0.kill_player();
        for entity in &player {
            commands.entity(entity).despawn();
        }
        println!("Игрок погиб: монстр добрался до его клетки");
    }
}
