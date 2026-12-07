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

pub const WINDOW_TITLE: &str = "Лабораторная работа №11";

// ===================================
// Декали
// ===================================

/// Меш, материал и текстура декали — следа от взрыва (данные
/// демонстрационного примера). Текстура имеет альфа-канал.
pub const DECAL_MESH_FILE: &str = "assets/meshes/Decal.obj";
pub const DECAL_MATERIAL_FILE: &str = "assets/materials/DecalMaterial.txt";
pub const DECAL_TEXTURE_FILE: &str = "assets/textures/decal.png";

/// Высота декали над основанием: декаль лежит в плоскости основания,
/// от борьбы за буфер глубины её защищает смещение глубины.
pub const DECAL_HEIGHT: f32 = 0.0;

/// Смещение глубины декали в единицах буфера глубины. Положительное
/// значение приближает фрагменты к камере, не изменяя положения декали.
pub const DECAL_DEPTH_BIAS: f32 = 3.0;

/// Наибольшее количество декалей на сцене: новая декаль заменяет
/// самую старую.
pub const MAX_DECALS: usize = 10;

/// Клетка проверочной декали, создаваемой при запуске, как
/// в демонстрационном примере (клетка, где игрок начинает игру).
pub const TEST_DECAL_CELL: Option<(i32, i32)> = Some((1, 19));
