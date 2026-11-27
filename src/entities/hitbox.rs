use bevy::prelude::*;

#[derive(Component, Clone, Copy)]
pub struct Hitbox {
    pub size: Vec2,
    pub offset: Vec2,
}
