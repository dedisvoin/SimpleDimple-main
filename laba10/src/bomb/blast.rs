use bevy::prelude::*;

use crate::logic::Direction;

/// Объект в клетке с точки зрения взрыва.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// Разрушается взрывом: лёгкий блок, игрок, монстр.
    Fragile,
    /// Не разрушается и задерживает взрыв: тяжёлый и граничный блоки.
    Solid,
}

/// Клетки, объекты в которых уничтожает бомба в клетке `center`.
pub fn blast(
    center: IVec2,
    radius: i32,
    target_at: impl Fn(IVec2) -> Option<Target>,
) -> Vec<IVec2> {
    let mut hits = Vec::new();
    if target_at(center) == Some(Target::Fragile) {
        hits.push(center);
    }
    for direction in Direction::ALL {
        for step in 1..=radius {
            let cell = center + direction.offset() * step;
            match target_at(cell) {
                None => continue,
                Some(Target::Fragile) => {
                    hits.push(cell);
                    break;
                }
                Some(Target::Solid) => break,
            }
        }
    }
    hits
}
