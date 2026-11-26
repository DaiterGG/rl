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
    let mut spawners = spawners.iter();
    let Some(spawner) = spawners.next() else {
        return false;
    };

    assert!(
        spawners.next().is_none(),
        "Expected at most one Spawner component, found multiple"
    );

    spawner.enemy_bucket > 0
}

pub fn update(mut commands: Commands, mut spawners: Query<&mut Spawner>) {
    let mut spawners = spawners.iter_mut();
    let Some(mut spawner) = spawners.next() else {
        return;
    };

    assert!(
        spawners.next().is_none(),
        "Expected at most one Spawner component, found multiple"
    );

    if spawner.take_pending_enemy() {
        super::enemy::spawn(&mut commands);
    }
}
