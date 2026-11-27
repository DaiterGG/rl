use bevy::prelude::*;

use crate::entities::{enemy::Enemy, player::Player, velocity::Velocity};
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
