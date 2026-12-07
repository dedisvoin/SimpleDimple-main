use bevy::prelude::*;
use bevy::window::PresentMode;
use bevy::winit::WinitSettings;

mod bomb;
mod camera;
mod config;
mod decals;
mod game;
mod ground;
mod hud;
mod loading;
mod logic;
mod materials;
mod monsters;
mod scene;
mod schedule;

use bomb::BombPlugin;
use camera::CameraPlugin;
use decals::DecalsPlugin;
use game::GamePlugin;
use ground::GroundPlugin;
use hud::HudPlugin;
use monsters::MonstersPlugin;
use scene::ScenePlugin;
use schedule::SchedulePlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: config::WINDOW_TITLE.to_string(),
                present_mode: PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(WinitSettings::continuous())
        .insert_resource(ClearColor(Color::srgb(0.0, 0.0, 0.0)))
        .add_plugins((
            SchedulePlugin,
            GamePlugin,
            GroundPlugin,
            MonstersPlugin,
            BombPlugin,
            ScenePlugin,
            CameraPlugin,
            DecalsPlugin,
            HudPlugin,
        ))
        .run();
}
