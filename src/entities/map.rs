use std::collections::HashMap;

use bevy::prelude::*;

use super::enemy::EnemyKind;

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
pub struct Map {
    pub level: LevelName,
    pub tiles: Vec<IVec2>,
    pub walls: HashMap<IVec2, ()>,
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

    pub fn generate_walls(&mut self) {
        self.walls.clear();

        for x in -1..=MAP_WIDTH {
            self.walls.insert(IVec2::new(x, -1), ());
            self.walls.insert(IVec2::new(x, MAP_HEIGHT), ());
        }

        for y in 0..MAP_HEIGHT {
            self.walls.insert(IVec2::new(-1, y), ());
            self.walls.insert(IVec2::new(MAP_WIDTH, y), ());
        }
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

pub fn init(commands: &mut Commands) {
    commands.spawn(Spawner::default());
    let mut map = Map::new();
    map.generate_walls();
    commands.spawn(map);
    spawn_debug_checkerboard(commands);
    super::player::init(commands, Vec2::new(0.0, 0.0));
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
    players: Query<&Transform, With<super::player::Player>>,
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
        super::enemy::spawn(
            &mut commands,
            kind,
            player_position.translation.truncate() + offset,
        );
    }
}
