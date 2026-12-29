use bevy::prelude::*;

use crate::collision::{CollisionShape, CollisionType};

#[derive(Component)]
pub struct Hitbox {
    pub kind: CollisionType,
    pub shape: CollisionShape,
    pub size: Vec2,
    pub offset: Vec2,
}
