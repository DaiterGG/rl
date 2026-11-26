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
