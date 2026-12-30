use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Modifier {
    pub kind: ModifierKind,
    pub state: ModifierState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierKind {
    BaseDamage,
    BaseVelocity,
    HitboxSize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModifierState {
    pub base_damage: f32,
    pub base_velocity: Vec2,
    pub hitbox_size: Vec2,
}
