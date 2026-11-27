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
    is_player: bool,
    is_enemy: bool,
}

pub fn apply_player_input(mut players: Query<(&MovementInput, &mut Velocity), With<Player>>) {
    for (input, mut velocity) in &mut players {
        velocity.0 = input.0 * PLAYER_SPEED;
    }
}

pub fn separate_overlapping_hitboxes(
    time: Res<Time>,
    mut hitboxes: ParamSet<(
        Query<
            (
                Entity,
                &Transform,
                &Hitbox,
                &Velocity,
                Option<&Player>,
                Option<&Enemy>,
            ),
            Without<Wall>,
        >,
        Query<&mut Velocity, Without<Wall>>,
    )>,
) {
    let delta_seconds = time.delta_secs();
    if delta_seconds <= f32::EPSILON {
        return;
    }

    let mut bodies: Vec<_> = hitboxes
        .p0()
        .iter()
        .filter_map(|(entity, transform, hitbox, velocity, player, enemy)| {
            let is_player = player.is_some();
            let is_enemy = enemy.is_some();
            (is_player || is_enemy).then_some(PushBody {
                entity,
                center: transform.translation.truncate()
                    + velocity.0 * delta_seconds
                    + hitbox.offset,
                radius: hitbox.size.length() / 2.0,
                velocity: velocity.0,
                is_player,
                is_enemy,
            })
        })
        .collect();

    for first_index in 0..bodies.len() {
        for second_index in first_index + 1..bodies.len() {
            let (before_second, from_second) = bodies.split_at_mut(second_index);
            let first = &mut before_second[first_index];
            let second = &mut from_second[0];
            let is_player_enemy_pair =
                (first.is_player && second.is_enemy) || (first.is_enemy && second.is_player);
            if !is_player_enemy_pair {
                continue;
            }

            let between_centers = second.center - first.center;
            let distance = between_centers.length();
            let minimum_distance = first.radius + second.radius;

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
            first.velocity -= velocity_change;
            second.velocity += velocity_change;
        }
    }

    let mut velocities = hitboxes.p1();
    for body in bodies {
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
