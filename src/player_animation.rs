use bevy::prelude::*;

use crate::{
    player::Player,
    tuning::{TuningId, TuningValues},
    velocity::Velocity,
};

const MOVEMENT_INDICATOR_RADIUS: f32 = 1.5;
const MOVEMENT_INDICATOR_DOT_RADIUS: f32 = 0.2;
const MOVEMENT_INDICATOR_DOT_COLOR: Color = Color::srgb(1.0, 0.85, 0.2);
const INDICATOR_DEPTH: f32 = 0.1;

#[derive(Component)]
pub struct MovementIndicator {
    pub last_direction: Vec2,
    angle: f32,
}

#[derive(Component)]
pub struct MovementIndicatorVisual;

impl Default for MovementIndicator {
    fn default() -> Self {
        Self {
            last_direction: Vec2::Y,
            angle: std::f32::consts::FRAC_PI_2,
        }
    }
}

#[derive(Clone, Copy)]
pub struct MovementIndicatorOrbit {
    offset: Vec2,
    semi_major: f32,
    semi_minor: f32,
}

impl MovementIndicatorOrbit {
    pub fn from_tuning(tuning: &TuningValues) -> Self {
        let offset = Vec2::new(
            tuning.get(TuningId::PlayerAnimationOffsetX),
            tuning.get(TuningId::PlayerAnimationOffsetY),
        );
        let eccentricity = tuning.get(TuningId::PlayerAnimationEccentricity);
        let semi_major = MOVEMENT_INDICATOR_RADIUS * tuning.get(TuningId::PlayerAnimationScale);
        let semi_minor = semi_major * (1.0 - eccentricity * eccentricity).sqrt();

        Self {
            offset,
            semi_major,
            semi_minor,
        }
    }

    pub fn point_at_angle(self, angle: f32) -> Vec2 {
        self.offset + ellipse_point(angle, self.semi_major, self.semi_minor)
    }
}

pub fn spawn_movement_indicator_visuals(
    mut commands: Commands,
    players: Query<Entity, (With<Player>, Added<MovementIndicator>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let players: Vec<_> = players.iter().collect();
    if players.is_empty() {
        return;
    }

    let mesh = meshes.add(Circle::new(MOVEMENT_INDICATOR_DOT_RADIUS));
    let material = materials.add(ColorMaterial::from_color(MOVEMENT_INDICATOR_DOT_COLOR));

    for player in players {
        commands.spawn((
            Mesh2d(mesh.clone()),
            MeshMaterial2d(material.clone()),
            MovementIndicatorVisual,
            Transform::default(),
            ChildOf(player),
        ));
    }
}

pub fn update_movement_indicator_direction(
    time: Res<Time<Virtual>>,
    tuning: Res<TuningValues>,
    mut players: Query<(&Velocity, &mut MovementIndicator, &Children), With<Player>>,
    mut visuals: Query<&mut Transform, With<MovementIndicatorVisual>>,
) {
    let orbit = MovementIndicatorOrbit::from_tuning(&tuning);
    let follow_factor =
        (time.delta_secs() * tuning.get(TuningId::PlayerAnimationFollowSpeed)).clamp(0.0, 1.0);

    for (velocity, mut indicator, children) in &mut players {
        if velocity.0.length_squared() > f32::EPSILON {
            indicator.last_direction = velocity.0.normalize();
        }

        let target_angle = ellipse_angle_for_direction(
            indicator.last_direction,
            orbit.semi_major,
            orbit.semi_minor,
        );
        indicator.angle = lerp_angle(indicator.angle, target_angle, follow_factor);
        let ellipse_point = ellipse_point(indicator.angle, orbit.semi_major, orbit.semi_minor);
        let marker_offset = orbit.offset + ellipse_point;
        let depth = marker_depth(ellipse_point);
        for child in children.iter() {
            if let Ok(mut transform) = visuals.get_mut(child) {
                transform.translation = marker_offset.extend(depth);
            }
        }
    }
}

fn lerp_angle(current: f32, target: f32, factor: f32) -> f32 {
    let difference = (target - current + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    (current + difference * factor + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI
}

fn ellipse_angle_for_direction(direction: Vec2, semi_major: f32, semi_minor: f32) -> f32 {
    (semi_major * direction.y).atan2(semi_minor * direction.x)
}

fn ellipse_point(angle: f32, semi_major: f32, semi_minor: f32) -> Vec2 {
    Vec2::new(semi_major * angle.cos(), semi_minor * angle.sin())
}

fn marker_depth(ellipse_point: Vec2) -> f32 {
    if ellipse_point.y > 0.0 {
        -INDICATOR_DEPTH
    } else {
        INDICATOR_DEPTH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ellipse_point_preserves_direction_and_reaches_ellipse_boundary() {
        let direction = Vec2::new(1.0, 1.0).normalize();
        let angle = ellipse_angle_for_direction(direction, 2.0, 1.0);
        let point = ellipse_point(angle, 2.0, 1.0);

        assert!(point.x > 0.0 && point.y > 0.0);
        assert!((point.y / point.x - direction.y / direction.x).abs() < 0.00001);
        assert!(((point.x / 2.0).powi(2) + (point.y / 1.0).powi(2) - 1.0).abs() < 0.00001);
    }

    #[test]
    fn interpolated_angle_stays_on_ellipse_and_takes_shortest_path() {
        let angle = lerp_angle(std::f32::consts::PI - 0.1, -std::f32::consts::PI + 0.1, 0.5);
        let point = ellipse_point(angle, 2.0, 1.0);

        assert!(point.x < 0.0);
        assert!(((point.x / 2.0).powi(2) + point.y.powi(2) - 1.0).abs() < 0.00001);
    }

    #[test]
    fn indicator_depth_is_based_on_ellipse_center_not_player_center() {
        let offset = Vec2::new(0.0, 2.0);
        let below_ellipse_center = ellipse_point(-std::f32::consts::FRAC_PI_2, 1.0, 1.0);
        assert!(offset.y + below_ellipse_center.y > 0.0);
        assert!(marker_depth(below_ellipse_center) > 0.0);

        let offset = Vec2::new(0.0, -2.0);
        let above_ellipse_center = ellipse_point(std::f32::consts::FRAC_PI_2, 1.0, 1.0);
        assert!(offset.y + above_ellipse_center.y < 0.0);
        assert!(marker_depth(above_ellipse_center) < 0.0);
    }
}
