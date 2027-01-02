use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use crate::{
    collision::CollisionType,
    enemy::EnemyKind,
    game_state::GameState,
    hitbox::{CollisionShape, Hitbox},
};

const OUTSIDE_BACKGROUND_MARGIN: f32 = 64.0;
const PLAYABLE_MIN: IVec2 = IVec2::new(0, 0);
const PLAYABLE_MAX: IVec2 = IVec2::new(19, 19);
const MIN_ENEMY_SPAWN_DISTANCE: f32 = 2.0;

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
    level: LevelName,
    tiles: Vec<IVec2>,
    tile_positions: HashSet<IVec2>,
    walls: HashMap<IVec2, Entity>,
    floor_tiles: HashMap<IVec2, Entity>,
}

impl Map {
    pub fn new() -> Self {
        let tiles = (PLAYABLE_MIN.y..=PLAYABLE_MAX.y)
            .flat_map(|y| (PLAYABLE_MIN.x..=PLAYABLE_MAX.x).map(move |x| IVec2::new(x, y)))
            .collect();

        Self::from_tiles(tiles)
    }

    pub fn from_tiles(tiles: Vec<IVec2>) -> Self {
        let tile_positions = tiles.iter().copied().collect();

        Self {
            level: LevelName::Level1,
            tiles,
            tile_positions,
            walls: HashMap::new(),
            floor_tiles: HashMap::new(),
        }
    }

    pub fn update(&mut self, commands: &mut Commands, parent: Entity, coordinates: Vec<IVec2>) {
        let mut changed_tiles = HashSet::new();

        for coordinate in coordinates {
            if self.tile_positions.insert(coordinate) {
                self.tiles.push(coordinate);
                changed_tiles.insert(coordinate);
            }
        }

        if changed_tiles.is_empty() {
            return;
        }

        for position in &changed_tiles {
            spawn_floor_tile(commands, &mut self.floor_tiles, parent, *position);
        }
        sync_walls_near_tiles(commands, self, parent, &changed_tiles);
    }

    pub fn wall_entities(&self) -> &HashMap<IVec2, Entity> {
        &self.walls
    }
}

pub fn sync_walls(commands: &mut Commands, map: &mut Map, parent: Entity) {
    sync_floor_tiles(commands, map, parent);

    let mut wall_positions = HashSet::new();
    for tile in &map.tile_positions {
        for y in -1..=1 {
            for x in -1..=1 {
                if x == 0 && y == 0 {
                    continue;
                }

                let position = *tile + IVec2::new(x, y);
                if !map.tile_positions.contains(&position) {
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
        spawn_wall(commands, map, parent, position);
    }
}

fn sync_walls_near_tiles(
    commands: &mut Commands,
    map: &mut Map,
    parent: Entity,
    changed_tiles: &HashSet<IVec2>,
) {
    let mut buffered_wall_positions = HashSet::new();
    for tile in changed_tiles {
        for y in -1..=1 {
            for x in -1..=1 {
                buffered_wall_positions.insert(*tile + IVec2::new(x, y));
            }
        }
    }

    for position in buffered_wall_positions {
        let should_be_wall = !map.tile_positions.contains(&position)
            && (-1..=1).any(|y| {
                (-1..=1).any(|x| {
                    (x != 0 || y != 0)
                        && map.tile_positions.contains(&(position + IVec2::new(x, y)))
                })
            });

        if should_be_wall {
            spawn_wall(commands, map, parent, position);
        } else if let Some(entity) = map.walls.remove(&position) {
            commands.entity(entity).despawn();
        }
    }
}

fn spawn_wall(commands: &mut Commands, map: &mut Map, parent: Entity, position: IVec2) {
    if map.walls.contains_key(&position) {
        return;
    }

    let entity = commands
        .spawn((
            Name::new(format!("Wall ({}, {})", position.x, position.y)),
            Wall,
            Sprite::from_color(Color::srgb(0.0, 0.0, 1.0), Vec2::ONE),
            Transform::from_xyz(position.x as f32, position.y as f32, 0.0),
            ChildOf(parent),
            Hitbox {
                kind: CollisionType::Wall,
                shape: CollisionShape::Rectangle { size: Vec2::ONE },
                offset: Vec2::ZERO,
            },
        ))
        .id();
    map.walls.insert(position, entity);
}

fn spawn_outside_background(commands: &mut Commands, parent: Entity) {
    let size = Vec2::new(
        (PLAYABLE_MAX.x - PLAYABLE_MIN.x + 1) as f32 + OUTSIDE_BACKGROUND_MARGIN * 2.0,
        (PLAYABLE_MAX.y - PLAYABLE_MIN.y + 1) as f32 + OUTSIDE_BACKGROUND_MARGIN * 2.0,
    );
    let transform = Transform::from_xyz(
        (PLAYABLE_MIN.x as f32 + PLAYABLE_MAX.x as f32) * 0.5,
        (PLAYABLE_MIN.y as f32 + PLAYABLE_MAX.y as f32) * 0.5,
        -2.0,
    );
    commands.spawn((
        Name::new("Outside Background"),
        Sprite::from_color(Color::srgb(0.0, 0.0, 1.0), size),
        transform,
        ChildOf(parent),
    ));
}

fn sync_floor_tiles(commands: &mut Commands, map: &mut Map, parent: Entity) {
    let obsolete_tiles: Vec<_> = map
        .floor_tiles
        .iter()
        .filter_map(|(position, entity)| {
            (!map.tile_positions.contains(position)).then_some((*position, *entity))
        })
        .collect();

    for (position, entity) in obsolete_tiles {
        map.floor_tiles.remove(&position);
        commands.entity(entity).despawn();
    }

    for position in &map.tile_positions {
        spawn_floor_tile(commands, &mut map.floor_tiles, parent, *position);
    }
}

fn spawn_floor_tile(
    commands: &mut Commands,
    floor_tiles: &mut HashMap<IVec2, Entity>,
    parent: Entity,
    position: IVec2,
) {
    if floor_tiles.contains_key(&position) {
        return;
    }

    let color = if (position.x + position.y).rem_euclid(2) == 0 {
        Color::srgb(0.16, 0.16, 0.18)
    } else {
        Color::srgb(0.22, 0.22, 0.24)
    };

    let entity = commands
        .spawn((
            Name::new(format!("Floor Tile ({}, {})", position.x, position.y)),
            FloorTile,
            Sprite::from_color(color, Vec2::ONE),
            Transform::from_xyz(position.x as f32, position.y as f32, -1.0),
            ChildOf(parent),
        ))
        .id();
    floor_tiles.insert(position, entity);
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
    let map_entity = commands
        .spawn((
            Name::new("Map"),
            DespawnOnExit(GameState::GameCombat),
            Transform::default(),
        ))
        .id();
    commands.spawn((
        Name::new("Enemy Spawner"),
        Spawner::default(),
        ChildOf(map_entity),
    ));
    let mut map = Map::new();
    sync_walls(commands, &mut map, map_entity);
    commands.entity(map_entity).insert(map);
    spawn_outside_background(commands, map_entity);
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
    enemies: Query<&Transform, (With<crate::enemy::Enemy>, Without<crate::player::Player>)>,
    maps: Query<&Map>,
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

    let mut maps = maps.iter();
    let Some(map) = maps.next() else {
        return;
    };

    assert!(
        maps.next().is_none(),
        "Expected at most one Map component, found multiple"
    );

    let available_tiles = available_spawn_tiles(
        map,
        player_position.translation.truncate(),
        enemies
            .iter()
            .map(|transform| transform.translation.truncate()),
    );
    if available_tiles.is_empty() {
        return;
    }

    if let Some(kind) = spawner.take_pending_enemy() {
        let tile = available_tiles[rand::random_range(0..available_tiles.len())];
        crate::enemy::spawn(&mut commands, kind, tile.as_vec2());
    }
}

fn available_spawn_tiles(
    map: &Map,
    player_position: Vec2,
    enemy_positions: impl Iterator<Item = Vec2>,
) -> Vec<IVec2> {
    let occupied_tiles: HashSet<_> = enemy_positions
        .map(|position| IVec2::new(position.x.round() as i32, position.y.round() as i32))
        .collect();
    let minimum_distance_squared = MIN_ENEMY_SPAWN_DISTANCE.powi(2);

    map.tile_positions
        .iter()
        .copied()
        .filter(|tile| {
            !occupied_tiles.contains(tile)
                && tile.as_vec2().distance_squared(player_position) >= minimum_distance_squared
        })
        .collect()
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

    #[test]
    fn enemy_spawn_tiles_are_free_and_at_least_two_tiles_from_player() {
        let map = Map::from_tiles(vec![
            IVec2::new(0, 0),
            IVec2::new(1, 0),
            IVec2::new(2, 0),
            IVec2::new(3, 0),
        ]);
        let enemy_positions = [Vec2::new(3.0, 0.0)];

        let available =
            available_spawn_tiles(&map, Vec2::new(0.0, 0.0), enemy_positions.into_iter());

        assert_eq!(available, vec![IVec2::new(2, 0)]);
    }

    fn setup_large_map(mut commands: Commands) {
        let wall_position = IVec2::new(MAP_SIZE / 2, MAP_SIZE / 2);
        let tiles = (0..MAP_SIZE)
            .flat_map(|y| (0..MAP_SIZE).map(move |x| IVec2::new(x, y)))
            .filter(|position| *position != wall_position)
            .collect();
        let map_entity = commands
            .spawn((Transform::default(), DespawnOnExit(GameState::GameCombat)))
            .id();
        let mut map = Map::from_tiles(tiles);
        sync_walls(&mut commands, &mut map, map_entity);

        let entity = *map
            .wall_entities()
            .get(&wall_position)
            .expect("Expected a wall at the map center");
        commands.insert_resource(WallUnderTest {
            entity,
            initial_count: map.wall_entities().len(),
        });
        commands.entity(map_entity).insert(map);
    }

    fn destroy_one_wall(
        mut commands: Commands,
        mut request: ResMut<RecalculateWall>,
        mut maps: Query<(Entity, &mut Map)>,
    ) {
        if !request.0 {
            return;
        }
        request.0 = false;

        let (map_entity, mut map) = maps.single_mut().expect("Expected exactly one map");
        map.update(
            &mut commands,
            map_entity,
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
        assert_eq!(map.wall_entities().len(), initial_wall_count - 1);
        assert!(
            map.floor_tiles
                .contains_key(&IVec2::new(MAP_SIZE / 2, MAP_SIZE / 2))
        );
        println!("100x100 map: destroyed one wall; recalculation took {elapsed:?}");
    }
}
