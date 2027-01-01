use bevy::prelude::*;

use crate::{
    debug::{DebugScreen, DebugUi},
    player::Player,
    tuning::{TuningId, TuningValues},
    velocity::Velocity,
};

const MOVEMENT_INDICATOR_RADIUS: f32 = 1.5;
const MOVEMENT_INDICATOR_DOT_RADIUS: f32 = 0.2;
const ELLIPSE_SEGMENTS: usize = 64;

#[derive(Component)]
pub struct MovementIndicator {
    last_direction: Vec2,
}

impl Default for MovementIndicator {
    fn default() -> Self {
        Self {
            last_direction: Vec2::Y,
        }
    }
}

pub fn draw_movement_indicator(
    mut gizmos: Gizmos,
    mut players: Query<(&Transform, &Velocity, &mut MovementIndicator), With<Player>>,
    tuning: Res<TuningValues>,
    debug_ui: Res<DebugUi>,
) {
    for (transform, velocity, mut indicator) in &mut players {
        if velocity.0.length_squared() > f32::EPSILON {
            indicator.last_direction = velocity.0.normalize();
        }

        let player_position = transform.translation.truncate();
        let offset = Vec2::new(
            tuning.get(TuningId::PlayerAnimationOffsetX),
            tuning.get(TuningId::PlayerAnimationOffsetY),
        );
        let eccentricity = tuning.get(TuningId::PlayerAnimationEccentricity);
        let scale = tuning.get(TuningId::PlayerAnimationScale);
        let semi_major = MOVEMENT_INDICATOR_RADIUS * scale;
        let semi_minor = semi_major * (1.0 - eccentricity * eccentricity).sqrt();
        let marker_position = player_position
            + offset
            + ellipse_point(indicator.last_direction, semi_major, semi_minor);

        if debug_ui.panel_open
            && debug_ui.screen == DebugScreen::View
            && debug_ui.player_animation_edit_enabled
        {
            draw_ellipse(
                &mut gizmos,
                player_position + offset,
                semi_major,
                semi_minor,
            );
        }
        gizmos.circle_2d(
            marker_position,
            MOVEMENT_INDICATOR_DOT_RADIUS,
            Color::srgb(1.0, 0.85, 0.2),
        );
    }
}

fn ellipse_point(direction: Vec2, semi_major: f32, semi_minor: f32) -> Vec2 {
    let inverse_radius =
        ((direction.x / semi_major).powi(2) + (direction.y / semi_minor).powi(2)).sqrt();
    direction / inverse_radius
}

fn draw_ellipse(gizmos: &mut Gizmos, center: Vec2, semi_major: f32, semi_minor: f32) {
    let mut previous = center + Vec2::new(semi_major, 0.0);
    for segment in 1..=ELLIPSE_SEGMENTS {
        let angle = std::f32::consts::TAU * segment as f32 / ELLIPSE_SEGMENTS as f32;
        let current = center + Vec2::new(semi_major * angle.cos(), semi_minor * angle.sin());
        gizmos.line_2d(previous, current, Color::srgba(0.95, 0.8, 0.2, 0.55));
        previous = current;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ellipse_point_preserves_direction_and_reaches_ellipse_boundary() {
        let direction = Vec2::new(1.0, 1.0).normalize();
        let point = ellipse_point(direction, 2.0, 1.0);

        assert!(point.x > 0.0 && point.y > 0.0);
        assert!(((point.x / 2.0).powi(2) + (point.y / 1.0).powi(2) - 1.0).abs() < 0.00001);
    }
}
