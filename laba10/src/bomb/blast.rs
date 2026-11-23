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

#[cfg(test)]
mod tests {
    use super::{Target, blast};
    use bevy::prelude::IVec2;

    #[test]
    fn hits_only_the_first_object_on_each_ray() {
        let objects = [
            (IVec2::new(0, 0), Target::Fragile), // игрок в клетке бомбы
            (IVec2::new(1, 0), Target::Fragile), // ближайший лёгкий блок
            (IVec2::new(2, 0), Target::Fragile), // объект за блоком
            (IVec2::new(0, 2), Target::Solid),   // тяжёлый блок
            (IVec2::new(0, 3), Target::Fragile), // объект за тяжёлым блоком
            (IVec2::new(1, 1), Target::Fragile), // диагональ
        ];
        let target_at = |cell| {
            objects
                .iter()
                .find(|(position, _)| *position == cell)
                .map(|(_, target)| *target)
        };

        let hits = blast(IVec2::ZERO, 3, target_at);

        assert_eq!(hits, [IVec2::new(0, 0), IVec2::new(1, 0)]);
    }

    #[test]
    fn solid_block_stops_the_ray_before_the_next_object() {
        let objects = [
            (IVec2::new(1, 0), Target::Solid),
            (IVec2::new(2, 0), Target::Fragile),
        ];
        let target_at = |cell| {
            objects
                .iter()
                .find(|(position, _)| *position == cell)
                .map(|(_, target)| *target)
        };

        assert!(blast(IVec2::ZERO, 2, target_at).is_empty());
    }
}
