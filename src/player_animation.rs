use bevy::prelude::*;

use crate::{player::Player, velocity::Velocity};

const MOVEMENT_INDICATOR_RADIUS: f32 = 1.5;
const MOVEMENT_INDICATOR_DOT_RADIUS: f32 = 0.2;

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
) {
    for (transform, velocity, mut indicator) in &mut players {
        if velocity.0.length_squared() > f32::EPSILON {
            indicator.last_direction = velocity.0.normalize();
        }

        let player_position = transform.translation.truncate();
        let marker_position =
            player_position + indicator.last_direction * MOVEMENT_INDICATOR_RADIUS;

        gizmos.circle_2d(
            player_position,
            MOVEMENT_INDICATOR_RADIUS,
            Color::srgba(0.95, 0.8, 0.2, 0.35),
        );
        gizmos.circle_2d(
            marker_position,
            MOVEMENT_INDICATOR_DOT_RADIUS,
            Color::srgb(1.0, 0.85, 0.2),
        );
    }
}
