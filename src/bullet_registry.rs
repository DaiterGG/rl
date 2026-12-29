use bevy::prelude::*;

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

pub fn base_stats(kind: BulletKind) -> BulletStats {
    match kind {
        BulletKind::Bullet => BulletStats {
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
    fn returns_base_stats_for_bullet_kind() {
        assert_eq!(
            base_stats(BulletKind::Bullet),
            BulletStats {
                base_damage: 1,
                base_velocity: Vec2::new(0.0, 10.0),
                hitbox_size: Vec2::new(0.25, 0.25),
            }
        );
    }
}
