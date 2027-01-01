use bevy::prelude::*;

use crate::{
    debug::{DebugScreen, DebugUi},
    player::Player,
    player_animation::MovementIndicatorOrbit,
    tuning::TuningValues,
};

pub fn draw_movement_indicator(
    mut gizmos: Gizmos,
    players: Query<&Transform, With<Player>>,
    tuning: Res<TuningValues>,
    debug_ui: Res<DebugUi>,
) {
    let orbit = MovementIndicatorOrbit::from_tuning(&tuning);

    for transform in &players {
        let player_position = transform.translation.truncate();
        if debug_ui.panel_open
            && debug_ui.screen == DebugScreen::View
            && debug_ui.player_animation_edit_enabled
        {
            let points = orbit.outline_points(player_position);
            for segment in points.windows(2) {
                gizmos.line_2d(segment[0], segment[1], Color::srgba(0.95, 0.8, 0.2, 0.55));
            }
        }
    }
}
