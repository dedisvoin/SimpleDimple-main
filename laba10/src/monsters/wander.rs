//! Чистое правило выбора направления, не зависит от ECS и rand.
use crate::logic::Direction;
use bevy::prelude::IVec2;

pub fn choose_direction(
    from: IVec2,
    last_move: Option<Direction>,
    is_free: impl Fn(IVec2) -> bool,
    pick: impl FnOnce(usize) -> usize,
) -> Option<Direction> {
    let directions = [
        Direction::Up,
        Direction::Right,
        Direction::Down,
        Direction::Left,
    ];
    let mut options: Vec<_> = directions
        .into_iter()
        .filter(|direction| is_free(from + direction.offset()))
        .collect();
    if options.len() > 1
        && let Some(last) = last_move
    {
        let reverse = match last {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        };
        options.retain(|direction| *direction != reverse);
    }
    if options.is_empty() {
        None
    } else {
        Some(options[pick(options.len()) % options.len()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn continues_in_corridor() {
        let from = IVec2::new(2, 2);
        assert_eq!(
            choose_direction(
                from,
                Some(Direction::Right),
                |p| p == IVec2::new(1, 2) || p == IVec2::new(3, 2),
                |_| 0
            ),
            Some(Direction::Right)
        );
    }
    #[test]
    fn reverses_only_at_dead_end() {
        let from = IVec2::new(2, 2);
        assert_eq!(
            choose_direction(
                from,
                Some(Direction::Right),
                |p| p == IVec2::new(1, 2),
                |_| 0
            ),
            Some(Direction::Left)
        );
    }
    #[test]
    fn locked_stays() {
        assert_eq!(choose_direction(IVec2::ZERO, None, |_| false, |_| 0), None);
    }
    #[test]
    fn crossing_excludes_reverse() {
        let from = IVec2::new(2, 2);
        assert_eq!(
            choose_direction(
                from,
                Some(Direction::Down),
                |_| true,
                |n| {
                    assert_eq!(n, 3);
                    1 // [Right, Down, Left] без разворота вверх
                }
            ),
            Some(Direction::Down)
        );
    }
}
