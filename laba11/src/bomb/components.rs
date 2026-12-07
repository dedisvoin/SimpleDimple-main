use bevy::prelude::*;

use crate::config::BOMB_DELAY;

/// Бомба: занимает клетку и взрывается, когда истекает таймер.
#[derive(Component, Debug, Clone)]
pub struct Bomb {
    /// Время до взрыва.
    pub timer: Timer,
}

impl Default for Bomb {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(BOMB_DELAY, TimerMode::Once),
        }
    }
}

impl Bomb {
    pub fn seconds_left(&self) -> f32 {
        self.timer.remaining_secs().max(0.0)
    }
}
