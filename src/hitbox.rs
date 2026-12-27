use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitboxKind {
    Wall,
    Enemy,
    Player,
    Bullet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollisionResponse {
    None,
    Block,
    Push,
    Damage,
}

impl HitboxKind {
    pub fn response_to(self, other: Self) -> CollisionResponse {
        match (self, other) {
            (Self::Wall, Self::Player | Self::Enemy | Self::Bullet)
            | (Self::Player | Self::Enemy | Self::Bullet, Self::Wall) => CollisionResponse::Block,
            (Self::Player, Self::Enemy) | (Self::Enemy, Self::Player) => CollisionResponse::Push,
            (Self::Bullet, Self::Enemy) => CollisionResponse::Damage,
            _ => CollisionResponse::None,
        }
    }
}

#[derive(Component)]
pub struct Hitbox {
    pub kind: HitboxKind,
    pub size: Vec2,
    pub offset: Vec2,
}
