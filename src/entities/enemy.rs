use bevy::prelude::*;

#[derive(Component)]
pub struct Enemy;

impl Enemy {
    pub fn on_death(&self) {
        //todo: Define enemy death behavior.
    }
}

pub fn spawn(commands: &mut Commands) {
    commands.spawn(Enemy);
}
