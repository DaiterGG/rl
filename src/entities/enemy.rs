use bevy::prelude::*;

use super::map::Spawner;

#[derive(Component)]
pub struct Enemy;

impl Enemy {
    pub fn on_death(&self, spawner: &mut Spawner) {
        spawner.register_enemy_death();
    }
}

pub fn spawn(commands: &mut Commands) {
    commands.spawn(Enemy);
}
