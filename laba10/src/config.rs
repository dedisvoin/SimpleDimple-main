use bevy::prelude::*;

/// Путь к файлу описания внешнего вида объектов.
pub const APPEARANCE_FILE: &str = "assets/GameObjectsDescription.json";
/// Путь к файлу уровня.
pub const LEVEL_PATH: &str = "assets/levels/level01.txt";

/// Материал основания (Фонг) и текстуры основания.
pub const GROUND_MATERIAL_FILE: &str = "assets/materials/PlaneMaterial.txt";
pub const GROUND_TEXTURE_FILE: &str = "assets/textures/plane.jpg";
pub const NOISE_TEXTURE_FILE: &str = "assets/textures/noise.png";
pub const GROUND_TEXTURE_REPEAT: f32 = 4.0;

/// Скорость перемещения игрока, клеток в секунду.
pub const PLAYER_SPEED: f32 = 3.0;
/// Скорость перемещения игрока, толкающего лёгкий объект, клеток в секунду.
pub const PUSH_SPEED: f32 = 2.0;
/// Скорость перемещения монстра, клеток в секунду.
pub const MONSTER_SPEED: f32 = 1.6;

/// Размер одной ячейки карты в мировых единицах.
pub const CELL_SIZE: f32 = 1.0;
/// Высота центра объекта над плоскостью основания.
pub const OBJECT_HEIGHT: f32 = 0.5;

/// Параметры бомбы.
pub const BOMB_DELAY: f32 = 3.0;
pub const BLAST_RADIUS: i32 = 2;

/// Начальная позиция камеры.
pub const CAMERA_POSITION: Vec3 = Vec3::new(18.0, 22.0, 26.0);
/// Начальная позиция источника света.
pub const LIGHT_POSITION: Vec3 = Vec3::new(12.0, 20.0, 10.0);

pub const WINDOW_TITLE: &str = "Лабораторная работа №10";
