use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulletKind {
    Bullet,
    Bullet44,
    Bullet55,
    Bullet9,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BulletStats {
    pub base_damage: u32,
    pub base_velocity: Vec2,
    pub hitbox_size: Vec2,
}

pub fn base_stats(kind: BulletKind) -> BulletStats {
    match kind {
        BulletKind::Bullet => BulletStats {
            base_damage: 1,
            base_velocity: Vec2::new(0.0, 10.0),
            hitbox_size: Vec2::new(0.25, 0.25),
        },
        BulletKind::Bullet44 => BulletStats {
            base_damage: 1,
            base_velocity: Vec2::new(0.0, 10.0),
            hitbox_size: Vec2::new(0.25, 0.25),
        },
        BulletKind::Bullet55 => BulletStats {
            base_damage: 1,
            base_velocity: Vec2::new(0.0, 10.0),
            hitbox_size: Vec2::new(0.25, 0.25),
        },
        BulletKind::Bullet9 => BulletStats {
            base_damage: 1,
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
        let expected = BulletStats {
            base_damage: 1,
            base_velocity: Vec2::new(0.0, 10.0),
            hitbox_size: Vec2::new(0.25, 0.25),
        };
        for kind in [
            BulletKind::Bullet,
            BulletKind::Bullet44,
            BulletKind::Bullet55,
            BulletKind::Bullet9,
        ] {
            assert_eq!(base_stats(kind), expected);
        }
    }
}
