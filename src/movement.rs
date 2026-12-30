use bevy::prelude::*;

use crate::input_events::{InputAction, InputState};
use crate::{
    debug_ui::DebugUi,
    enemy::Enemy,
    player::Player,
    tuning::{TuningId, TuningValues},
    velocity::Velocity,
};

pub fn reset_character_velocity(
    mut characters: Query<&mut Velocity, Or<(With<Player>, With<Enemy>)>>,
) {
    for mut velocity in &mut characters {
        velocity.0 = Vec2::ZERO;
    }
}

pub fn apply_player_input(
    debug_ui: Res<DebugUi>,
    input_state: Res<InputState>,
    tuning: Res<TuningValues>,
    mut players: Query<&mut Velocity, With<Player>>,
) {
    if debug_ui.enabled {
        return;
    }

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
    let velocity = direction.normalize_or_zero() * tuning.get(TuningId::PlayerSpeed);

    for mut player_velocity in &mut players {
        player_velocity.0 = velocity;
    }
}
