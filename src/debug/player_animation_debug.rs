use bevy::prelude::*;

use crate::{
    debug::{DebugScreen, DebugUi},
    player::Player,
    player_animation::MovementIndicatorOrbit,
    tuning::TuningValues,
};

const ELLIPSE_SEGMENTS: usize = 64;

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
            let mut previous = player_position + orbit.point_at_angle(0.0);
            for segment in 1..=ELLIPSE_SEGMENTS {
                let angle = std::f32::consts::TAU * segment as f32 / ELLIPSE_SEGMENTS as f32;
                let current = player_position + orbit.point_at_angle(angle);
                gizmos.line_2d(previous, current, Color::srgba(0.95, 0.8, 0.2, 0.55));
                previous = current;
            }
        }
    }
}
