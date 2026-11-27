use bevy::prelude::*;

use crate::entities::{
    enemy::Enemy,
    hitbox::{CollisionResponse, Hitbox},
    map::{Map, Wall},
    player::Player,
    velocity::Velocity,
};
use crate::systems::input_events::{InputAction, InputState};

const PLAYER_SPEED: f32 = 10.0;

pub fn reset_character_velocity(
    mut characters: Query<&mut Velocity, Or<(With<Player>, With<Enemy>)>>,
) {
    for mut velocity in &mut characters {
        velocity.0 = Vec2::ZERO;
    }
}

pub fn apply_player_input(
    input_state: Res<InputState>,
    mut players: Query<&mut Velocity, With<Player>>,
) {
    let mut direction = Vec2::ZERO;
    if input_state.is_pressed(InputAction::MoveUp) {
        direction.y += 1.0;
    }
    if input_state.is_pressed(InputAction::MoveDown) {
        direction.y -= 1.0;
    }
    if input_state.is_pressed(InputAction::MoveLeft) {
        direction.x -= 1.0;
    }
    if input_state.is_pressed(InputAction::MoveRight) {
        direction.x += 1.0;
    }
    let velocity = direction.normalize_or_zero() * PLAYER_SPEED;

    for mut player_velocity in &mut players {
        player_velocity.0 = velocity;
    }
}

pub fn separate_overlapping_hitboxes(
    time: Res<Time>,
    mut players: Query<(&Transform, &Hitbox, &mut Velocity), With<Player>>,
    mut enemies: Query<(&Transform, &Hitbox, &mut Velocity), (With<Enemy>, Without<Player>)>,
) {
    let delta_seconds = time.delta_secs();
    if delta_seconds <= f32::EPSILON {
        return;
    }

    let (player_transform, player_hitbox, mut player_velocity) = players
        .single_mut()
        .expect("Expected exactly one Player component");
    let player_center = player_transform.translation.truncate()
        + player_velocity.0 * delta_seconds
        + player_hitbox.offset;
    let player_radius = player_hitbox.size.length() / 2.0;

    for (enemy_transform, enemy_hitbox, mut enemy_velocity) in &mut enemies {
        if player_hitbox.kind.response_to(enemy_hitbox.kind) != CollisionResponse::Push {
            continue;
        }

        let enemy_center = enemy_transform.translation.truncate()
            + enemy_velocity.0 * delta_seconds
            + enemy_hitbox.offset;
        let between_centers = enemy_center - player_center;
        let distance = between_centers.length();
        let minimum_distance = player_radius + enemy_hitbox.size.length() / 2.0;

        if distance >= minimum_distance {
            continue;
        }

        let direction = if distance > f32::EPSILON {
            between_centers / distance
        } else {
            Vec2::X
        };
        let push = direction * ((minimum_distance - distance) / 2.0);
        let velocity_change = push / delta_seconds;
        player_velocity.0 -= velocity_change;
        enemy_velocity.0 += velocity_change;
    }
}

pub fn integrate_velocity(
    time: Res<Time>,
    maps: Query<&Map>,
    mut movers: Query<(&mut Transform, &Velocity, &Hitbox)>,
) {
    let mut maps = maps.iter();
    let Some(map) = maps.next() else {
        return;
    };

    assert!(
        maps.next().is_none(),
        "Expected at most one Map component, found multiple"
    );

    let delta_seconds = time.delta_secs();
    for (mut transform, velocity, hitbox) in &mut movers {
        let position = velocity.next_position(
            transform.translation.truncate(),
            delta_seconds,
            hitbox,
            &map.walls,
        );
        transform.translation.x = position.x;
        transform.translation.y = position.y;
    }
}
