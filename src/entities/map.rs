use bevy::prelude::*;

#[derive(Component, Default)]
pub struct Spawner {
    enemy_bucket: usize,
}

pub fn init(commands: &mut Commands) {
    commands.spawn(Spawner::default());
}

impl Spawner {
    pub fn register_enemy_death(&mut self) {
        self.enemy_bucket = self.enemy_bucket.saturating_add(1);
    }

    fn take_pending_enemy(&mut self) -> bool {
        if self.enemy_bucket == 0 {
            return false;
        }

        self.enemy_bucket -= 1;
        true
    }
}

pub fn has_pending_enemies(spawners: Query<&Spawner>) -> bool {
    spawners.iter().any(|spawner| spawner.enemy_bucket > 0)
}

pub fn update(mut commands: Commands, mut spawners: Query<&mut Spawner>) {
    for mut spawner in &mut spawners {
        if spawner.take_pending_enemy() {
            super::enemy::spawn(&mut commands);
        }
    }
}
