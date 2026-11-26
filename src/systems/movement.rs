use bevy::prelude::*;

use crate::entities::{
    hitbox::Hitbox,
    map::Map,
    player::{MovementInput, Player},
    velocity::Velocity,
};

const PLAYER_SPEED: f32 = 10.0;

pub fn apply_player_input(mut players: Query<(&MovementInput, &mut Velocity), With<Player>>) {
    for (input, mut velocity) in &mut players {
        velocity.0 = input.0 * PLAYER_SPEED;
    }
}

pub fn integrate_velocity(
    time: Res<Time>,
    maps: Query<&Map>,
    mut players: Query<(&mut Transform, &Velocity, &Hitbox), With<Player>>,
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

    for (mut transform, velocity, hitbox) in &mut players {
        let current_position = transform.translation.truncate();
        let movement = velocity.0 * delta_seconds;
        let after_position = current_position + movement;
        let mut overlapping_walls: Vec<_> = map
            .walls
            .keys()
            .copied()
            .filter(|wall| wall_overlaps(after_position, hitbox, *wall))
            .collect();
        overlapping_walls.sort_by_key(|wall| (wall.x, wall.y));

        let position = clamp_to_walls(after_position, movement, hitbox, &overlapping_walls);
        transform.translation.x = position.x;
        transform.translation.y = position.y;
    }
}

fn wall_overlaps(position: Vec2, hitbox: &Hitbox, wall: IVec2) -> bool {
    let hitbox_center = position + hitbox.offset;
    let wall_center = Vec2::new(wall.x as f32, wall.y as f32);
    let half_size = hitbox.size / 2.0 + Vec2::splat(0.5);
    (hitbox_center.x - wall_center.x).abs() < half_size.x
        && (hitbox_center.y - wall_center.y).abs() < half_size.y
}

fn clamp_to_walls(mut position: Vec2, movement: Vec2, hitbox: &Hitbox, walls: &[IVec2]) -> Vec2 {
    let half_size = hitbox.size / 2.0;

    for wall in walls {
        if !wall_overlaps(position, hitbox, *wall) {
            continue;
        }

        let wall_center = Vec2::new(wall.x as f32, wall.y as f32);
        let hitbox_center = position + hitbox.offset;
        let overlap_x = half_size.x + 0.5 - (hitbox_center.x - wall_center.x).abs();
        let overlap_y = half_size.y + 0.5 - (hitbox_center.y - wall_center.y).abs();

        let clamp_x = overlap_x < overlap_y
            || (overlap_x == overlap_y && movement.x.abs() >= movement.y.abs());

        if clamp_x {
            let side = if hitbox_center.x < wall_center.x {
                -1.0
            } else if hitbox_center.x > wall_center.x {
                1.0
            } else if movement.x > 0.0 {
                -1.0
            } else {
                1.0
            };
            position.x = wall_center.x + side * (half_size.x + 0.5) - hitbox.offset.x;
        } else {
            let side = if hitbox_center.y < wall_center.y {
                -1.0
            } else if hitbox_center.y > wall_center.y {
                1.0
            } else if movement.y > 0.0 {
                -1.0
            } else {
                1.0
            };
            position.y = wall_center.y + side * (half_size.y + 0.5) - hitbox.offset.y;
        }
    }

    position
}
