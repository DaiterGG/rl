use bevy::prelude::*;

use super::{health::Hp, hitbox::Hitbox, inventory::Inventory, velocity::Velocity};

#[derive(Component)]
pub struct Player;

pub fn init(commands: &mut Commands, position: Vec2) {
    commands.spawn((
        Player,
        Inventory::default(),
        Hp(1),
        MovementInput(Vec2::ZERO),
        Velocity(Vec2::ZERO),
        Hitbox {
            size: Vec2::ONE,
            offset: Vec2::ZERO,
        },
        Transform::from_translation(position.extend(0.0)),
        Sprite::from_color(Color::srgb(0., 0.9, 0.), Vec2::new(1.0, 1.0)),
    ));
}

#[derive(Component, Default)]
pub struct MovementInput(pub Vec2);
