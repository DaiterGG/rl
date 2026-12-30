use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use crate::{
    collision::CollisionType,
    enemy::EnemyKind,
    hitbox::{CollisionShape, Hitbox},
};

const ENEMY_SPAWN_RADIUS: f32 = 20.0;
const CHECKERBOARD_HALF_EXTENT: i32 = 32;
const MAP_WIDTH: i32 = 20;
const MAP_HEIGHT: i32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelName {
    Level1,
    Level2,
    Level3,
}

#[derive(Component)]
pub struct Wall;

#[derive(Component)]
pub struct Map {
    pub level: LevelName,
    pub tiles: Vec<IVec2>,
    pub walls: HashMap<IVec2, Entity>,
}

impl Map {
    pub fn new() -> Self {
        let tiles = (0..MAP_HEIGHT)
            .flat_map(|y| (0..MAP_WIDTH).map(move |x| IVec2::new(x, y)))
            .collect();

        Self {
            level: LevelName::Level1,
            tiles,
            walls: HashMap::new(),
        }
    }

    pub fn generate_walls(&mut self, commands: &mut Commands) {
        sync_walls(commands, self);
    }
}

pub fn delete_walls(commands: &mut Commands, map: &mut Map, coordinates: Vec<IVec2>) {
    for coordinate in coordinates {
        if !map.tiles.contains(&coordinate) {
            map.tiles.push(coordinate);
        }
    }

    sync_walls(commands, map);
}

fn sync_walls(commands: &mut Commands, map: &mut Map) {
    let tile_positions: HashSet<_> = map.tiles.iter().copied().collect();
    let mut wall_positions = HashSet::new();
    for tile in &map.tiles {
        for y in -1..=1 {
            for x in -1..=1 {
                if x == 0 && y == 0 {
                    continue;
                }

                let position = *tile + IVec2::new(x, y);
                if !tile_positions.contains(&position) {
                    wall_positions.insert(position);
                }
            }
        }
    }

    let obsolete_walls: Vec<_> = map
        .walls
        .iter()
        .filter_map(|(position, entity)| {
            (!wall_positions.contains(position)).then_some((*position, *entity))
        })
        .collect();

    for (position, entity) in obsolete_walls {
        map.walls.remove(&position);
        commands.entity(entity).despawn();
    }

    for position in wall_positions {
        if map.walls.contains_key(&position) {
            continue;
        }

        let entity = commands
            .spawn((
                Wall,
                Sprite::from_color(Color::srgb(0.0, 0.0, 1.0), Vec2::ONE),
                Transform::from_xyz(position.x as f32, position.y as f32, 0.0),
                Hitbox {
                    kind: CollisionType::Wall,
                    shape: CollisionShape::Rectangle { size: Vec2::ONE },
                    offset: Vec2::ZERO,
                },
            ))
            .id();
        map.walls.insert(position, entity);
    }
}

#[derive(Component)]
pub struct Spawner {
    enemy_bucket: u32,
}
impl Default for Spawner {
    fn default() -> Self {
        Self { enemy_bucket: 3 }
    }
}

pub fn init(commands: &mut Commands, player_health: f32) {
    commands.spawn(Spawner::default());
    let mut map = Map::new();
    map.generate_walls(commands);
    commands.spawn(map);
    spawn_debug_checkerboard(commands);
    crate::player::init(commands, Vec2::new(0.0, 0.0), player_health);
}

fn spawn_debug_checkerboard(commands: &mut Commands) {
    for y in -CHECKERBOARD_HALF_EXTENT..CHECKERBOARD_HALF_EXTENT {
        for x in -CHECKERBOARD_HALF_EXTENT..CHECKERBOARD_HALF_EXTENT {
            let color = if (x + y).rem_euclid(2) == 0 {
                Color::srgb(0.16, 0.16, 0.18)
            } else {
                Color::srgb(0.22, 0.22, 0.24)
            };

            commands.spawn((
                Sprite::from_color(color, Vec2::ONE),
                Transform::from_xyz(x as f32, y as f32, -1.0),
            ));
        }
    }
}

impl Spawner {
    pub fn register_enemy_death(&mut self) {
        self.enemy_bucket = self.enemy_bucket.saturating_add(1);
    }

    fn take_pending_enemy(&mut self) -> Option<EnemyKind> {
        if self.enemy_bucket == 0 {
            return None;
        }

        self.enemy_bucket -= 1;
        Some(if rand::random::<bool>() {
            EnemyKind::Creep
        } else {
            EnemyKind::Launcher
        })
    }
}

pub fn update(
    mut commands: Commands,
    mut spawners: Query<&mut Spawner>,
    players: Query<&Transform, With<crate::player::Player>>,
) {
    let mut spawners = spawners.iter_mut();
    let Some(mut spawner) = spawners.next() else {
        return;
    };

    assert!(
        spawners.next().is_none(),
        "Expected at most one Spawner component, found multiple"
    );

    let mut players = players.iter();
    let Some(player_position) = players.next() else {
        return;
    };

    assert!(
        players.next().is_none(),
        "Expected at most one Player component, found multiple"
    );

    if let Some(kind) = spawner.take_pending_enemy() {
        let angle = rand::random_range(0.0..std::f32::consts::TAU);
        let radius = ENEMY_SPAWN_RADIUS * rand::random::<f32>().sqrt();
        let offset = Vec2::new(angle.cos(), angle.sin()) * radius;
        crate::enemy::spawn(
            &mut commands,
            kind,
            player_position.translation.truncate() + offset,
        );
    }
}
