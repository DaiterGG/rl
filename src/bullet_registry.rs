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
            shot_delay: 0.2,
            reload_delay: 0.1,
        },
        BulletKind::Bullet55 => ModifierState {
            base_damage: 1.0,
            base_velocity: Vec2::new(0.0, 10.0),
            hitbox_size: Vec2::new(0.25, 0.25),
            shot_delay: 0.2,
            reload_delay: 0.1,
        },
        BulletKind::Bullet9 => ModifierState {
            base_damage: 1.0,
            base_velocity: Vec2::new(0.0, 10.0),
            hitbox_size: Vec2::new(0.25, 0.25),
            shot_delay: 0.05,
            reload_delay: 0.1,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_base_stats_for_each_bullet_kind() {
        for (kind, shot_delay, reload_delay) in [
            (BulletKind::Bullet44, 0.2, 1.5),
            (BulletKind::Bullet55, 0.0, 0.0),
            (BulletKind::Bullet9, 0.05, 3.0),
        ] {
            assert_eq!(
                base_stats(kind),
                ModifierState {
                    base_damage: 1.0,
                    base_velocity: Vec2::new(0.0, 10.0),
                    hitbox_size: Vec2::new(0.25, 0.25),
                    shot_delay,
                    reload_delay,
                }
            );
        }
    }
}
