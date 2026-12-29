use bevy::prelude::*;

use crate::collision::CollisionType;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CollisionShape {
    Rectangle { size: Vec2 },
}

#[derive(Component)]
pub struct Hitbox {
    pub kind: CollisionType,
    pub shape: CollisionShape,
    pub offset: Vec2,
}

impl Hitbox {
    pub fn size(&self) -> Vec2 {
        match self.shape {
            CollisionShape::Rectangle { size } => size,
        }
    }
}
