use bevy::prelude::*;

#[derive(Component, Default)]
pub struct PlayerInventory {
    pub active_slots: [Option<Entity>; 2],
    pub back_slots: [Option<Entity>; 2],
}
