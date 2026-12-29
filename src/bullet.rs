use bevy::prelude::*;

use crate::{collision::CollisionType, hitbox::Hitbox, velocity::Velocity};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulletKind {
    Bullet,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BulletStats {
    pub base_damage: u32,
    pub base_velocity: Vec2,
    pub hitbox_size: Vec2,
}

pub const BULLET_STATS: [(BulletKind, BulletStats); 1] = [(
    BulletKind::Bullet,
    BulletStats {
        base_damage: 1,
        base_velocity: Vec2::new(0.0, 10.0),
        hitbox_size: Vec2::new(0.25, 0.25),
    },
)];

impl BulletKind {
    pub fn stats(self) -> &'static BulletStats {
        BULLET_STATS
            .iter()
            .find_map(|(kind, stats)| (*kind == self).then_some(stats))
            .expect("Every BulletKind should have an entry in BULLET_STATS")
    }
}

#[derive(Component)]
pub struct Bullet {
    pub kind: BulletKind,
    pub damage: u32,
}

impl Bullet {
    pub fn on_hit(&mut self) {
        //todo
    }
}

pub fn spawn(
    commands: &mut Commands,
    kind: BulletKind,
    damage: u32,
    position: Vec2,
    velocity: Vec2,
    mut hitbox: Hitbox,
) -> Entity {
    hitbox.kind = CollisionType::Bullet;
    commands
        .spawn((
            Bullet { kind, damage },
            Sprite::from_color(Color::srgb(1.0, 0.75, 0.1), hitbox.size()),
            hitbox,
            Velocity(velocity),
            Transform::from_translation(position.extend(0.0)),
        ))
        .id()
}
