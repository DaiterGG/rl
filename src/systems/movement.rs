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

pub fn integrate_velocity(
    time: Res<Time>,
    maps: Query<&Map>,
    mut movers: Query<(Entity, &mut Transform, &Hitbox, Option<&Velocity>)>,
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
    let wall_entities: HashSet<_> = map.walls.values().copied().collect();
    let mut bodies = Vec::new();

    for (entity, transform, hitbox, velocity) in &mut movers {
        if wall_entities.contains(&entity) {
            continue;
        }

        let movement = velocity.map_or(Vec2::ZERO, |velocity| velocity.0 * delta_seconds);
        let position = transform.translation.truncate() + movement;
        bodies.push((entity, position, movement, *hitbox));
    }

    for first_index in 0..bodies.len() {
        for second_index in first_index + 1..bodies.len() {
            let (before_second, from_second) = bodies.split_at_mut(second_index);
            let first = &mut before_second[first_index];
            let second = &mut from_second[0];
            Velocity::separate_pair(&mut first.1, &first.3, &mut second.1, &second.3);
        }
    }

    for (_, position, movement, hitbox) in &mut bodies {
        *position = Velocity::clamp_position_to_walls(*position, *movement, hitbox, &map.walls);
    }

    for (entity, position, _, _) in bodies {
        let (_, mut transform, _, _) = movers
            .get_mut(entity)
            .expect("A body should remain queryable during velocity integration");
        transform.translation.x = position.x;
        transform.translation.y = position.y;
    }
}
