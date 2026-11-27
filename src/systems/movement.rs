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

    let (player, mut player_velocity) = {
        let mut players = hitboxes.p0().iter();
        let Some((entity, transform, hitbox, velocity)) = players.next() else {
            return;
        };
        assert!(
            players.next().is_none(),
            "Expected at most one Player component, found multiple"
        );

        (
            PushBody {
                entity,
                center: transform.translation.truncate()
                    + velocity.0 * delta_seconds
                    + hitbox.offset,
                radius: hitbox.size.length() / 2.0,
            },
            velocity.0,
        )
    };
    let enemies: Vec<_> = hitboxes
        .p1()
        .iter()
        .map(|(entity, transform, hitbox, velocity)| PushBody {
            entity,
            center: transform.translation.truncate() + velocity.0 * delta_seconds + hitbox.offset,
            radius: hitbox.size.length() / 2.0,
        })
        .collect();

    let mut velocities = hitboxes.p2();
    for enemy in enemies {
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
        player_velocity -= velocity_change;
        let mut enemy_velocity = velocities
            .get_mut(enemy.entity)
            .expect("An enemy should remain queryable during separation");
        enemy_velocity.0 += velocity_change;
    }

    let mut velocity = velocities
        .get_mut(player.entity)
        .expect("The player should remain queryable during separation");
    velocity.0 = player_velocity;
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
