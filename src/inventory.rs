use bevy::prelude::*;

#[derive(Component, Default)]
pub struct Inventory {
    pub slots: [Option<Entity>; 2],
}
