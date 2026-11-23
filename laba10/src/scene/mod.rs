//! Представление уровня и игровые сущности сцены.

mod game_object;
mod graphic_object;
mod light;

use std::collections::HashMap;

use bevy::image::ImageSamplerDescriptor;
use bevy::prelude::*;

use crate::{
    config::{APPEARANCE_FILE, CELL_SIZE, LIGHT_POSITION, OBJECT_HEIGHT},
    game::CurrentLevel,
    loading::{Appearance, ObjectKind, load_appearance},
    logic::Cell,
    schedule::GameSet,
};

pub use game_object::{GameObject, spawn_game_object, sync_game_objects};
pub use graphic_object::GraphicObject;
pub use light::{SceneLight, apply_light, spawn_scene_light};

/// Маркер сущности игрока.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Player;

/// Связь клеток уровня с сущностями, которые их изображают.
#[derive(Resource, Default)]
pub struct CellEntities(HashMap<IVec2, Entity>);

impl CellEntities {
    pub fn insert(&mut self, cell: IVec2, entity: Entity) -> Option<Entity> {
        self.0.insert(cell, entity)
    }

    #[allow(dead_code)]
    pub fn get(&self, cell: IVec2) -> Option<Entity> {
        self.0.get(&cell).copied()
    }

    pub fn relocate(&mut self, from: IVec2, to: IVec2) -> Option<Entity> {
        let entity = self.0.remove(&from)?;
        self.0.insert(to, entity);
        Some(entity)
    }

    pub fn remove(&mut self, cell: IVec2) -> Option<Entity> {
        self.0.remove(&cell)
    }
}

/// Геометрическая раскладка карты в мировых координатах.
#[derive(Debug, Clone, Copy)]
pub struct BoardLayout {
    center: Vec2,
}

impl BoardLayout {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            center: Vec2::new((width as f32 - 1.0) / 2.0, (height as f32 - 1.0) / 2.0),
        }
    }

    pub fn to_world(self, position: Vec2) -> Vec3 {
        let offset = (position - self.center) * CELL_SIZE;
        Vec3::new(offset.x, OBJECT_HEIGHT, offset.y)
    }
}

/// Создаёт игровой объект без графического меша (для динамических сущностей вроде бомбы).
pub fn create_static_object(layout: BoardLayout, position: IVec2) -> GameObject {
    let dummy_mesh = Handle::<Mesh>::default();
    let dummy_mat = Handle::<StandardMaterial>::default();
    let graphic = GraphicObject::new(Vec3::ZERO, 0.0, dummy_mesh, dummy_mat);
    GameObject::new(graphic, position, layout)
}

fn kind_for_cell(cell: Cell) -> Option<ObjectKind> {
    match cell {
        Cell::Empty => None,
        Cell::Light => Some(ObjectKind::LightObject),
        Cell::Heavy => Some(ObjectKind::HeavyObject),
        Cell::Border => Some(ObjectKind::BorderObject),
    }
}

fn spawn_typed_object(
    commands: &mut Commands,
    appearance: &Appearance,
    layout: BoardLayout,
    kind: ObjectKind,
    cell: IVec2,
) -> Result<Entity, String> {
    let (mesh, material) = match (
        appearance.meshes.get(&kind),
        appearance.materials.get(&kind),
    ) {
        (Some(m), Some(mat)) => (m.clone(), mat.clone()),
        _ => return Err(format!("вид объекта {kind:?} не описан в JSON-файле")),
    };
    let graphic = GraphicObject::new(Vec3::ZERO, 0.0, mesh, material);
    let object = GameObject::new(graphic, cell, layout);
    Ok(spawn_game_object(commands, object))
}

/// Плагин создания сцены, анимации объектов и обновления освещения.
pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CellEntities>()
            .insert_resource(SceneLight::new(LIGHT_POSITION))
            .add_systems(Startup, (setup_scene, setup_scene_light))
            .add_systems(Update, animate_game_objects.in_set(GameSet::Animation))
            .add_systems(
                Update,
                (sync_game_objects, apply_light).in_set(GameSet::Render),
            );
    }
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    level: Res<CurrentLevel>,
    mut cell_entities: ResMut<CellEntities>,
) {
    let layout = BoardLayout::new(level.0.width(), level.0.height());
    let sampler = ImageSamplerDescriptor::default();
    let appearance = load_appearance(
        APPEARANCE_FILE,
        &mut meshes,
        &mut materials,
        &mut images,
        sampler,
    )
    .unwrap_or_else(|error| panic!("Описание объектов: {error}"));

    for (position, cell) in level.0.objects() {
        let Some(kind) = kind_for_cell(cell) else {
            continue;
        };
        match spawn_typed_object(&mut commands, &appearance, layout, kind, position) {
            Ok(entity) => {
                cell_entities.insert(position, entity);
            }
            Err(error) => eprintln!("Клетка {position}: {error}"),
        }
    }

    match spawn_typed_object(
        &mut commands,
        &appearance,
        layout,
        ObjectKind::Player,
        level.0.player(),
    ) {
        Ok(entity) => {
            commands.entity(entity).insert(Player);
        }
        Err(error) => panic!("Игрок: {error}"),
    }

    for (index, &cell) in level.0.monsters().iter().enumerate() {
        match spawn_typed_object(
            &mut commands,
            &appearance,
            layout,
            ObjectKind::Monster,
            cell,
        ) {
            Ok(entity) => {
                commands.entity(entity).insert(crate::monsters::Monster {
                    index,
                    last_move: None,
                });
            }
            Err(error) => eprintln!("Монстр в клетке {cell}: {error}"),
        }
    }

    println!(
        "Поле {}×{}: игрок в клетке {}, монстров: {}",
        level.0.width(),
        level.0.height(),
        level.0.player(),
        level.0.monsters().len()
    );
    commands.insert_resource(appearance);
}

fn setup_scene_light(mut commands: Commands, light: Res<SceneLight>) {
    spawn_scene_light(&mut commands, &light);
}

fn animate_game_objects(time: Res<Time>, mut objects: Query<&mut GameObject>) {
    let seconds = time.delta_secs();
    for mut object in &mut objects {
        object.simulate(seconds);
    }
}
