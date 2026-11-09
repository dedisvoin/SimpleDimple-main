//! Автономные монстры: отдельная ECS-фича.
mod systems;
mod wander;

use crate::{
    logic::Direction,
    scene::{GameObject, spawn_game_object},
    schedule::GameSet,
};
use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy)]
pub struct Monster {
    pub index: usize,
    pub last_move: Option<Direction>,
}

/// Фабрика сущности монстра: использует существующую фабрику внешнего вида.
pub fn spawn_monster(commands: &mut Commands, object: GameObject, index: usize) -> Entity {
    let entity = spawn_game_object(commands, object);
    commands.entity(entity).insert(Monster {
        index,
        last_move: None,
    });
    entity
}

pub struct MonstersPlugin;
impl Plugin for MonstersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (systems::move_monsters, systems::catch_player)
                .chain()
                .after(crate::game::apply_game_rules)
                .in_set(GameSet::Logic),
        );
    }
}
