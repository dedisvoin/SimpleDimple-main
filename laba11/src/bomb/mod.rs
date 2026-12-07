//! Фича «бомба»: установка, таймер и взрыв.

mod blast;
mod components;
mod systems;

pub use blast::{Target, blast};
pub use components::Bomb;
pub use systems::{explode_bombs, place_bomb, show_new_bombs};

use bevy::prelude::*;

use crate::game::apply_game_rules;
use crate::monsters::systems::catch_player;
use crate::schedule::GameSet;

/// Команда игрока «поставить бомбу».
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaceBomb;

/// Событие «бомба взорвалась в клетке». Его получают фичи, которым
/// важен взрыв, например декали; сама бомба о них не знает.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BombExploded {
    /// Клетка, в которой стояла бомба.
    pub cell: IVec2,
}

/// Плагин бомбы.
pub struct BombPlugin;

impl Plugin for BombPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlaceBomb>()
            .add_message::<BombExploded>()
            .add_systems(
                Update,
                (
                    place_bomb.before(apply_game_rules),
                    explode_bombs.after(catch_player),
                )
                    .in_set(GameSet::Logic),
            )
            .add_systems(Update, show_new_bombs.in_set(GameSet::Render));
    }
}
