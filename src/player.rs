use bevy::prelude::*;

use crate::{
    collision::CollisionType,
    gun::{self, GunKind},
    health::Hp,
    hitbox::{CollisionShape, Hitbox},
    player_inventory::PlayerInventory,
    velocity::Velocity,
};

const MOVEMENT_INDICATOR_RADIUS: f32 = 1.5;
const MOVEMENT_INDICATOR_DOT_RADIUS: f32 = 0.2;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct MovementIndicator {
    last_direction: Vec2,
}

pub fn init(commands: &mut Commands, position: Vec2, health: f32) {
    let player = commands
        .spawn((
            Player,
            MovementIndicator {
                last_direction: Vec2::Y,
            },
            Hp(health),
            Velocity(Vec2::ZERO),
            Hitbox {
                kind: CollisionType::Player,
                shape: CollisionShape::Rectangle { size: Vec2::ONE },
                offset: Vec2::ZERO,
            },
            Transform::from_translation(position.extend(0.0)),
            Sprite::from_color(Color::srgb(0., 0.9, 0.), Vec2::new(1.0, 1.0)),
        ))
        .id();

    let pistol = gun::spawn(commands, player, GunKind::Pistol, Vec2::ZERO);
    commands.entity(player).insert(PlayerInventory {
        active_slots: [Some(pistol), None],
        back_slots: [None; 2],
    });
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
