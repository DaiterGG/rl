use bevy::prelude::*;

use crate::entities::{
    player::{MovementInput, Player},
    velocity::Velocity,
};

const PLAYER_SPEED: f32 = 10.0;

pub fn apply_player_input(mut players: Query<(&MovementInput, &mut Velocity), With<Player>>) {
    for (input, mut velocity) in &mut players {
        velocity.0 = input.0 * PLAYER_SPEED;
    }
}

pub fn integrate_velocity(time: Res<Time>, mut movers: Query<(&mut Transform, &Velocity)>) {
    let delta_seconds = time.delta_secs();

    for (mut transform, velocity) in &mut movers {
        transform.translation += (velocity.0 * delta_seconds).extend(0.0);
    }
}
