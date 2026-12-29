use bevy::prelude::*;

#[derive(Component, Default)]
pub struct PlayerInventory {
    pub slots: [Option<Entity>; 2],
}
