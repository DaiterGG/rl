use bevy::prelude::*;

#[derive(Component)]
pub struct Projectile {
    pub is_enemy: bool,
}

#[derive(Component)]
pub struct Damage(pub u32);
