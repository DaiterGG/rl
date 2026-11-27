use std::collections::HashSet;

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

pub fn separate_overlapping_hitboxes(
    maps: Query<&Map>,
    mut hitboxes: ParamSet<(Query<(Entity, &Transform, &Hitbox)>, Query<&mut Transform>)>,
) {
    let mut maps = maps.iter();
    let Some(map) = maps.next() else {
        return;
    };

    assert!(
        maps.next().is_none(),
        "Expected at most one Map component, found multiple"
    );

    let wall_entities: HashSet<_> = map.walls.values().copied().collect();
    let mut bodies: Vec<_> = hitboxes
        .p0()
        .iter()
        .filter(|(entity, _, _)| !wall_entities.contains(entity))
        .map(|(entity, transform, hitbox)| {
            (
                entity,
                transform.translation.truncate(),
                hitbox.offset,
                hitbox.size.length() / 2.0,
            )
        })
        .collect();

    for first_index in 0..bodies.len() {
        for second_index in first_index + 1..bodies.len() {
            let (before_second, from_second) = bodies.split_at_mut(second_index);
            let first = &mut before_second[first_index];
            let second = &mut from_second[0];
            let between_centers = (second.1 + second.2) - (first.1 + first.2);
            let distance = between_centers.length();
            let minimum_distance = first.3 + second.3;

            if distance >= minimum_distance {
                continue;
            }

            let direction = if distance > f32::EPSILON {
                between_centers / distance
            } else {
                Vec2::X
            };
            let push = direction * ((minimum_distance - distance) / 2.0);
            first.1 -= push;
            second.1 += push;
        }
    }

    let mut transforms = hitboxes.p1();
    for (entity, position, _, _) in bodies {
        let mut transform = transforms
            .get_mut(entity)
            .expect("A hitbox entity should remain queryable during separation");
        transform.translation.x = position.x;
        transform.translation.y = position.y;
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
