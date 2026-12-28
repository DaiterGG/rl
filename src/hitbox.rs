use bevy::prelude::*;

#[repr(u8)]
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
        const TABLE: [[CollisionResponse; 4]; 4] = [
            // Wall, Enemy, Player, Bullet
            [
                CollisionResponse::None,
                CollisionResponse::Block,
                CollisionResponse::Block,
                CollisionResponse::Block,
            ],
            [
                CollisionResponse::Block,
                CollisionResponse::None,
                CollisionResponse::Push,
                CollisionResponse::None,
            ],
            [
                CollisionResponse::Block,
                CollisionResponse::Push,
                CollisionResponse::None,
                CollisionResponse::None,
            ],
            [
                CollisionResponse::Block,
                CollisionResponse::Damage,
                CollisionResponse::None,
                CollisionResponse::None,
            ],
        ];

        TABLE[self as usize][other as usize]
    }
}

#[derive(Component)]
pub struct Hitbox {
    pub kind: HitboxKind,
    pub size: Vec2,
    pub offset: Vec2,
}
