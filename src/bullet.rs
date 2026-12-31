use bevy::prelude::*;

use crate::{
    bullet_registry::{self, BulletKind},
    collision::CollisionType,
    hitbox::{CollisionShape, Hitbox},
    modifier::ModifierState,
    velocity::Velocity,
};

#[derive(Component, Clone, Copy)]
pub struct InventoryBullet {
    pub kind: BulletKind,
    pub stats: ModifierState,
}

impl InventoryBullet {
    pub fn from_kind(kind: BulletKind) -> Self {
        Self {
            kind,
            stats: bullet_registry::base_stats(kind),
        }
    }

    pub fn apply_modifier_state(&mut self, modifier_state: ModifierState) {
        self.stats = self.stats + modifier_state;
    }
}

#[derive(Component)]
pub struct RealBullet {
    pub inventory_bullet: InventoryBullet,
}

impl RealBullet {
    pub fn on_hit(&mut self) {
        //todo
    }
}

pub fn spawn(
    commands: &mut Commands,
    inventory_bullet: InventoryBullet,
    position: Vec2,
    velocity: Vec2,
) -> Entity {
    let stats = inventory_bullet.stats;
    commands
        .spawn((
            RealBullet { inventory_bullet },
            Sprite::from_color(Color::srgb(1.0, 0.75, 0.1), stats.hitbox_size),
            Hitbox {
                kind: CollisionType::Bullet,
                shape: CollisionShape::Rectangle {
                    size: stats.hitbox_size,
                },
                offset: Vec2::ZERO,
            },
            Velocity(velocity),
            Transform::from_translation(position.extend(0.0)),
        ))
        .id()
}
