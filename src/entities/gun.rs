use bevy::prelude::*;

use crate::{
    entities::{inventory::Inventory, player::Player},
    systems::input_events::{InputAction, InputState},
};

const SHOT_DELAY_SECONDS: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GunKind {
    //todo: Add supported gun kinds.
}

#[derive(Component)]
pub struct Gun {
    pub kind: GunKind,
    pub shot_delay: f32,
    pub reload_delay: f32, //todo: Implement reload behavior.
}

impl Gun {
    pub fn shoot(&mut self, _commands: &mut Commands, _position: Vec2) {
        if self.shot_delay > 0.0 {
            return;
        }

        self.shot_delay = SHOT_DELAY_SECONDS;
        //todo: Spawn a bullet using this gun's bullet settings.
    }
}

pub fn update(
    time: Res<Time>,
    input_state: Res<InputState>,
    inventories: Query<&Inventory, With<Player>>,
    mut guns: Query<(&mut Gun, &GlobalTransform)>,
    mut commands: Commands,
) {
    let delta_seconds = time.delta_secs();

    for inventory in &inventories {
        let Some(gun_entity) = inventory.slots.iter().flatten().next() else {
            continue;
        };
        let (mut gun, global_transform) = guns
            .get_mut(*gun_entity)
            .expect("An occupied inventory slot should reference a Gun");

        gun.shot_delay = (gun.shot_delay - delta_seconds).max(0.0);
        if input_state.is_pressed(InputAction::Attack) {
            gun.shoot(&mut commands, global_transform.translation().truncate());
        }
    }
}

pub fn spawn(commands: &mut Commands, parent: Entity, kind: GunKind, position: Vec2) -> Entity {
    commands
        .spawn((
            Gun {
                kind,
                shot_delay: 0.0,
                reload_delay: 0.0,
            },
            Transform::from_translation(position.extend(0.0)),
            ChildOf(parent),
        ))
        .id()
}
