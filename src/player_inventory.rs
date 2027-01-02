use bevy::prelude::*;

#[derive(Component)]
pub struct PlayerInventory {
    pub active_slots: [Option<Entity>; 2],
    pub back_slots: [Option<Entity>; 2],
    pub selected_slot: usize,
}

impl Default for PlayerInventory {
    fn default() -> Self {
        Self {
            active_slots: [None; 2],
            back_slots: [None; 2],
            selected_slot: 1,
        }
    }
}
