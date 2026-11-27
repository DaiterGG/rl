use bevy::prelude::*;

use super::{hitbox::Hitbox, velocity::Velocity};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulletKind {
    //todo: Add supported bullet kinds.
}

#[derive(Component)]
pub struct Bullet {
    pub kind: BulletKind,
    pub damage: u32,
}

pub fn spawn(
    commands: &mut Commands,
    kind: BulletKind,
    damage: u32,
    position: Vec2,
    velocity: Vec2,
    hitbox: Hitbox,
) -> Entity {
    commands
        .spawn((
            Bullet { kind, damage },
            hitbox,
            Velocity(velocity),
            Transform::from_translation(position.extend(0.0)),
        ))
        .id()
}
