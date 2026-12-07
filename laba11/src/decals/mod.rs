pub mod components;
pub mod spawn;
pub mod systems;

pub use components::*;
pub use spawn::*;
pub use systems::*;

use crate::schedule::GameSet;
use bevy::prelude::*;

/// Плагин фичи декалей: общие ресурсы и обработка сообщений о взрывах.
pub struct DecalsPlugin;

impl Plugin for DecalsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DecalModes>()
            .add_systems(Startup, (init_decals, spawn_test_decal).chain())
            .add_systems(
                Update,
                (toggle_decal_modes, add_blast_decals).in_set(GameSet::Render),
            );
    }
}
