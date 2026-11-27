use bevy::prelude::*;

use crate::entities::{
    enemy::Enemy,
    hitbox::Hitbox,
    map::{Map, Wall},
    player::{MovementInput, Player},
    velocity::Velocity,
};

const PLAYER_SPEED: f32 = 10.0;

struct PushBody {
    entity: Entity,
    center: Vec2,
    radius: f32,
    velocity: Vec2,
}

pub fn apply_player_input(mut players: Query<(&MovementInput, &mut Velocity), With<Player>>) {
    for (input, mut velocity) in &mut players {
        velocity.0 = input.0 * PLAYER_SPEED;
    }
}

pub fn separate_overlapping_hitboxes(
    time: Res<Time>,
    mut hitboxes: ParamSet<(
        Query<(Entity, &Transform, &Hitbox, &Velocity), With<Player>>,
        Query<(Entity, &Transform, &Hitbox, &Velocity), With<Enemy>>,
        Query<&mut Velocity>,
    )>,
) {
    let delta_seconds = time.delta_secs();
    if delta_seconds <= f32::EPSILON {
        return;
    }

    let mut players: Vec<_> = hitboxes
        .p0()
        .iter()
        .map(|(entity, transform, hitbox, velocity)| PushBody {
            entity,
            center: transform.translation.truncate() + velocity.0 * delta_seconds + hitbox.offset,
            radius: hitbox.size.length() / 2.0,
            velocity: velocity.0,
        })
        .collect();
    let mut enemies: Vec<_> = hitboxes
        .p1()
        .iter()
        .map(|(entity, transform, hitbox, velocity)| PushBody {
            entity,
            center: transform.translation.truncate() + velocity.0 * delta_seconds + hitbox.offset,
            radius: hitbox.size.length() / 2.0,
            velocity: velocity.0,
        })
        .collect();

    for player in &mut players {
        for enemy in &mut enemies {
            let between_centers = enemy.center - player.center;
            let distance = between_centers.length();
            let minimum_distance = player.radius + enemy.radius;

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
            player.velocity -= velocity_change;
            enemy.velocity += velocity_change;
        }
    }

    let mut velocities = hitboxes.p2();
    for body in players.into_iter().chain(enemies) {
        let mut velocity_component = velocities
            .get_mut(body.entity)
            .expect("A hitbox entity should remain queryable during separation");
        velocity_component.0 = body.velocity;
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
