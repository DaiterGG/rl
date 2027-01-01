use bevy::prelude::*;

use crate::{player::Player, velocity::Velocity};

#[derive(Component)]
pub struct MovementIndicator {
    pub(crate) last_direction: Vec2,
}

impl Default for MovementIndicator {
    fn default() -> Self {
        Self {
            last_direction: Vec2::Y,
        }
    }
}

pub fn update_movement_indicator_direction(
    mut players: Query<(&Velocity, &mut MovementIndicator), With<Player>>,
) {
    for (velocity, mut indicator) in &mut players {
        if velocity.0.length_squared() > f32::EPSILON {
            indicator.last_direction = velocity.0.normalize();
        }
    }
}
