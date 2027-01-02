use bevy::prelude::*;

use crate::{
    collision::CollisionType,
    game_state::GameState,
    gun::{self, GunKind},
    health::Hp,
    hitbox::{CollisionShape, Hitbox},
    player_inventory::PlayerInventory,
    velocity::Velocity,
};

#[derive(Component)]
pub struct Player;

pub fn init(commands: &mut Commands, position: Vec2, health: f32) {
    let player = commands
        .spawn((
            DespawnOnExit(GameState::GameCombat),
            Name::new("Player"),
            Player,
            crate::player_animation::MovementIndicator::default(),
            Hp(health),
            Velocity(Vec2::ZERO),
            Hitbox {
                kind: CollisionType::Player,
                shape: CollisionShape::Rectangle { size: Vec2::ONE },
                offset: Vec2::ZERO,
            },
            Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
            Sprite::from_color(Color::srgb(0.0, 0.9, 0.0), Vec2::new(1.0, 1.0)),
        ))
        .id();

    let pistol = gun::spawn(commands, player, GunKind::Pistol, Vec2::ZERO);
    commands.entity(player).insert(PlayerInventory {
        active_slots: [Some(pistol), None],
        back_slots: [None; 2],
        selected_slot: 0,
    });
}
