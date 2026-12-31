use bevy::{app::AppExit, prelude::*};
use std::collections::HashSet;

use crate::{
    hitbox::Hitbox,
    map::Map,
    player::Player,
    tuning::{TuningId, TuningValues},
    velocity::Velocity,
};

const BOX_HALF_EXTENT: i32 = 2;
const PLAYER_WALL_X: f32 = -(BOX_HALF_EXTENT as f32);
const TEST_DURATION_SECONDS: f32 = 2.0;

pub(super) fn install(app: &mut App) {
    app.init_resource::<WallCollisionTestTimer>()
        .add_systems(PostStartup, setup_test)
        .add_systems(
            FixedUpdate,
            check_player_wall_collision.after(crate::velocity::integrate),
        );
}

#[derive(Resource)]
struct WallCollisionTestTimer {
    duration: Timer,
    log_interval: Timer,
}

impl Default for WallCollisionTestTimer {
    fn default() -> Self {
        Self {
            duration: Timer::from_seconds(TEST_DURATION_SECONDS, TimerMode::Once),
            log_interval: Timer::from_seconds(0.25, TimerMode::Repeating),
        }
    }
}

fn setup_test(
    mut commands: Commands,
    mut maps: Query<&mut Map>,
    mut players: Query<(&mut Transform, &mut Velocity), With<Player>>,
    mut tuning: ResMut<TuningValues>,
    mut keyboard: ResMut<ButtonInput<KeyCode>>,
) {
    let mut map = maps.single_mut().expect("Expected exactly one Map");
    map.tiles = (-BOX_HALF_EXTENT..=BOX_HALF_EXTENT)
        .flat_map(|y| (-BOX_HALF_EXTENT..=BOX_HALF_EXTENT).map(move |x| IVec2::new(x, y)))
        .collect();
    map.generate_walls(&mut commands);
    let expected_floor_tiles: HashSet<_> = map.tiles.iter().copied().collect();
    let actual_floor_tiles: HashSet<_> = map.floor_tiles.keys().copied().collect();
    assert_eq!(
        actual_floor_tiles, expected_floor_tiles,
        "Floor tiles should match the playable area after recalculating walls"
    );

    let (mut transform, mut velocity) = players.single_mut().expect("Expected exactly one Player");
    transform.translation = Vec2::ZERO.extend(0.0);
    velocity.0 = Vec2::ZERO;

    tuning.set(TuningId::PlayerSpeed, 30.0);
    keyboard.press(KeyCode::KeyA);
}

fn check_player_wall_collision(
    time: Res<Time<Fixed>>,
    mut timer: ResMut<WallCollisionTestTimer>,
    maps: Query<&Map>,
    players: Query<(&Transform, &Velocity, &Hitbox), With<Player>>,
    mut app_exit: MessageWriter<AppExit>,
) {
    let map = maps.single().expect("Expected exactly one Map");
    let (transform, velocity, hitbox) = players.single().expect("Expected exactly one Player");
    let position = transform.translation.truncate();

    timer.log_interval.tick(time.delta());
    if timer.log_interval.just_finished() {
        info!(
            "player-wall-collision: position={position:?}, velocity={:?}",
            velocity.0
        );
    }

    assert!(
        position.x >= PLAYER_WALL_X - 0.001,
        "Player passed through the left wall: position={position:?}, velocity={:?}",
        velocity.0
    );
    for wall in map.walls.keys() {
        assert!(
            !crate::collision::wall_overlaps(position, hitbox, *wall),
            "Player overlaps wall at {wall:?}: position={position:?}, velocity={:?}",
            velocity.0
        );
    }
    assert!(
        (velocity.0 - Vec2::new(-30.0, 0.0)).length() < 0.001,
        "Expected held-left velocity (-30, 0), got {:?}",
        velocity.0
    );

    if timer.duration.tick(time.delta()).just_finished() {
        assert!(
            (position.x - PLAYER_WALL_X).abs() < 0.001,
            "Expected player to stop at the left wall x={PLAYER_WALL_X}, got {position:?}"
        );
        info!(
            "player-wall-collision passed: position={position:?}, velocity={:?}",
            velocity.0
        );
        app_exit.write(AppExit::Success);
    }
}
