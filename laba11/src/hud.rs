//! Отображение FPS и количества выполненных ходов в заголовке окна.

use std::time::Duration;

use bevy::prelude::*;

use crate::{
    bomb::Bomb,
    decals::{Decal, DecalModes},
    game::CurrentLevel,
    ground::{Ground, GroundTexture, TextureFilter},
    schedule::GameSet,
};

/// Счётчик кадров в секунду.
#[derive(Resource, Default)]
pub struct FpsCounter {
    frames: u32,
    elapsed: Duration,
    fps: u32,
}

/// Плагин подсчёта FPS и обновления заголовка окна.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FpsCounter>()
            .add_systems(Update, update_fps.in_set(GameSet::Render))
            .add_systems(Update, update_window_title.in_set(GameSet::Render));
    }
}

/// Подсчитывает средний FPS за интервалы примерно по 0,2 секунды.
fn update_fps(time: Res<Time>, mut counter: ResMut<FpsCounter>) {
    counter.frames += 1;
    counter.elapsed += time.delta();

    let elapsed_secs = counter.elapsed.as_secs_f32();
    if elapsed_secs >= 0.2 {
        counter.fps = (counter.frames as f32 / elapsed_secs).max(0.0).round() as u32;
        counter.frames = 0;
        counter.elapsed = Duration::ZERO;
    }
}

/// Показывает FPS, игровые счётчики и режимы декалей в заголовке окна.
#[allow(clippy::too_many_arguments)]
fn update_window_title(
    mut windows: Query<&mut Window>,
    fps: Res<FpsCounter>,
    level: Res<CurrentLevel>,
    ground: Query<(&GroundTexture, &TextureFilter), With<Ground>>,
    bombs: Query<&Bomb>,
    decals: Query<&Decal>,
    decal_modes: Res<DecalModes>,
    mut last_title: Local<String>,
) {
    let status = if level.0.player_alive() {
        "Игрок жив"
    } else {
        "Игрок погиб"
    };
    let (texture, filter) = ground
        .iter()
        .next()
        .map_or(("—", "—"), |(t, f)| (t.label(), f.label()));
    let bomb = bombs
        .iter()
        .next()
        .map(|b| format!("{:.1} с", b.seconds_left()))
        .unwrap_or_else(|| "готова".to_string());
    let title = format!(
        "[{} FPS] [Ходы: {}] [Бомба: {}] [Декали: {}] [B: наложение {}] [O: глубина {}] [{}] [Текстура: {}] [Фильтр: {}]",
        fps.fps,
        level.0.moves(),
        bomb,
        decals.iter().count(),
        if decal_modes.blending {
            "вкл"
        } else {
            "выкл"
        },
        if decal_modes.depth_bias {
            "вкл"
        } else {
            "выкл"
        },
        status,
        texture,
        filter
    );
    if title == *last_title {
        return;
    }

    *last_title = title.clone();
    for mut window in &mut windows {
        window.title.clone_from(&title);
    }
}
