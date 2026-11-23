//! Автономные монстры: отдельная ECS-фича.
pub mod systems;
mod wander;

use crate::{logic::Direction, schedule::GameSet};
use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy)]
pub struct Monster {
    pub index: usize,
    pub last_move: Option<Direction>,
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
