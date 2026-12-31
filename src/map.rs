use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use crate::{
    collision::CollisionType,
    enemy::EnemyKind,
    hitbox::{CollisionShape, Hitbox},
};

const ENEMY_SPAWN_RADIUS: f32 = 20.0;
const OUTSIDE_BACKGROUND_MARGIN: f32 = 64.0;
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
pub struct FloorTile;

#[derive(Component)]
pub struct Map {
    pub level: LevelName,
    pub tiles: Vec<IVec2>,
    pub walls: HashMap<IVec2, Entity>,
    pub floor_tiles: HashMap<IVec2, Entity>,
    outside_background: Option<Entity>,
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
            floor_tiles: HashMap::new(),
            outside_background: None,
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
    sync_outside_background(commands, map, &tile_positions);
    sync_floor_tiles(commands, map, &tile_positions);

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

fn sync_outside_background(
    commands: &mut Commands,
    map: &mut Map,
    tile_positions: &HashSet<IVec2>,
) {
    if tile_positions.is_empty() {
        if let Some(background) = map.outside_background.take() {
            commands.entity(background).despawn();
        }
        return;
    }

    let Some(min_x) = tile_positions.iter().map(|position| position.x).min() else {
        return;
    };
    let Some(max_x) = tile_positions.iter().map(|position| position.x).max() else {
        return;
    };
    let Some(min_y) = tile_positions.iter().map(|position| position.y).min() else {
        return;
    };
    let Some(max_y) = tile_positions.iter().map(|position| position.y).max() else {
        return;
    };

    let size = Vec2::new(
        max_x as f32 - min_x as f32 + 1.0 + OUTSIDE_BACKGROUND_MARGIN * 2.0,
        max_y as f32 - min_y as f32 + 1.0 + OUTSIDE_BACKGROUND_MARGIN * 2.0,
    );
    let transform = Transform::from_xyz(
        (min_x as f32 + max_x as f32) * 0.5,
        (min_y as f32 + max_y as f32) * 0.5,
        -2.0,
    );
    let sprite = Sprite::from_color(Color::srgb(0.0, 0.0, 1.0), size);

    if let Some(background) = map.outside_background {
        commands.entity(background).insert((sprite, transform));
    } else {
        map.outside_background = Some(commands.spawn((sprite, transform)).id());
    }
}

fn sync_floor_tiles(commands: &mut Commands, map: &mut Map, tile_positions: &HashSet<IVec2>) {
    let obsolete_tiles: Vec<_> = map
        .floor_tiles
        .iter()
        .filter_map(|(position, entity)| {
            (!tile_positions.contains(position)).then_some((*position, *entity))
        })
        .collect();

    for (position, entity) in obsolete_tiles {
        map.floor_tiles.remove(&position);
        commands.entity(entity).despawn();
    }

    for position in tile_positions {
        if map.floor_tiles.contains_key(position) {
            continue;
        }

        let color = if (position.x + position.y).rem_euclid(2) == 0 {
            Color::srgb(0.16, 0.16, 0.18)
        } else {
            Color::srgb(0.22, 0.22, 0.24)
        };

        let entity = commands
            .spawn((
                FloorTile,
                Sprite::from_color(color, Vec2::ONE),
                Transform::from_xyz(position.x as f32, position.y as f32, -1.0),
            ))
            .id();
        map.floor_tiles.insert(*position, entity);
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
    crate::player::init(commands, Vec2::new(0.0, 0.0), player_health);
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    const MAP_SIZE: i32 = 100;

    #[derive(Resource, Default)]
    struct RecalculateWall(bool);

    #[derive(Resource)]
    struct WallUnderTest {
        entity: Entity,
        initial_count: usize,
    }

    fn setup_large_map(mut commands: Commands) {
        let wall_position = IVec2::new(MAP_SIZE / 2, MAP_SIZE / 2);
        let mut map = Map::new();
        map.tiles = (0..MAP_SIZE)
            .flat_map(|y| (0..MAP_SIZE).map(move |x| IVec2::new(x, y)))
            .filter(|position| *position != wall_position)
            .collect();
        map.generate_walls(&mut commands);

        let entity = *map
            .walls
            .get(&wall_position)
            .expect("Expected a wall at the map center");
        commands.insert_resource(WallUnderTest {
            entity,
            initial_count: map.walls.len(),
        });
        commands.spawn(map);
    }

    fn destroy_one_wall(
        mut commands: Commands,
        mut request: ResMut<RecalculateWall>,
        mut maps: Query<&mut Map>,
    ) {
        if !request.0 {
            return;
        }
        request.0 = false;

        let mut map = maps.single_mut().expect("Expected exactly one map");
        delete_walls(
            &mut commands,
            &mut map,
            vec![IVec2::new(MAP_SIZE / 2, MAP_SIZE / 2)],
        );
    }

    #[test]
    fn recalculating_one_wall_in_100_by_100_map_prints_duration() {
        let mut app = App::new();
        app.init_resource::<RecalculateWall>()
            .add_systems(Startup, setup_large_map)
            .add_systems(Update, destroy_one_wall);
        app.update();

        let (wall_entity, initial_wall_count) = {
            let wall_under_test = app.world().resource::<WallUnderTest>();
            (wall_under_test.entity, wall_under_test.initial_count)
        };
        assert!(app.world().get::<Wall>(wall_entity).is_some());

        app.world_mut().resource_mut::<RecalculateWall>().0 = true;
        let start = Instant::now();
        app.update();
        let elapsed = start.elapsed();

        assert!(app.world().get::<Wall>(wall_entity).is_none());
        let mut maps = app.world_mut().query::<&Map>();
        let map = maps.single(app.world()).expect("Expected exactly one map");
        assert_eq!(map.walls.len(), initial_wall_count - 1);
        assert!(
            map.floor_tiles
                .contains_key(&IVec2::new(MAP_SIZE / 2, MAP_SIZE / 2))
        );

        println!("100x100 map: destroyed one wall; recalculation took {elapsed:?}");
    }
}
