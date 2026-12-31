use bevy::prelude::*;

use crate::modifier::ModifierState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulletKind {
    Bullet44,
    Bullet55,
    Bullet9,
}

pub fn base_stats(kind: BulletKind) -> ModifierState {
    match kind {
        BulletKind::Bullet44 => ModifierState {
            base_damage: 1.0,
            base_velocity: Vec2::new(0.0, 10.0),
            hitbox_size: Vec2::new(0.25, 0.25),
            //TODO: add delays in here
        },
        BulletKind::Bullet55 => ModifierState {
            base_damage: 1.0,
            base_velocity: Vec2::new(0.0, 10.0),
            hitbox_size: Vec2::new(0.25, 0.25),
        },
        BulletKind::Bullet9 => ModifierState {
            base_damage: 1.0,
            base_velocity: Vec2::new(0.0, 10.0),
            hitbox_size: Vec2::new(0.25, 0.25),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_base_stats_for_each_bullet_kind() {
        let expected = ModifierState {
            base_damage: 1.0,
            base_velocity: Vec2::new(0.0, 10.0),
            hitbox_size: Vec2::new(0.25, 0.25),
        };
        for kind in [
            BulletKind::Bullet44,
            BulletKind::Bullet55,
            BulletKind::Bullet9,
        ] {
            assert_eq!(base_stats(kind), expected);
        }
    }
}
