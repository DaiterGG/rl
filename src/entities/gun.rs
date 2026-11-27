use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GunKind {
    //todo: Add supported gun kinds.
}

#[derive(Component)]
pub struct Gun {
    pub kind: GunKind,
}

impl Gun {
    pub fn shoot(&mut self) {
        //todo
    }
}

pub fn spawn(commands: &mut Commands, parent: Entity, kind: GunKind, position: Vec2) -> Entity {
    commands
        .spawn((
            Gun { kind },
            Transform::from_translation(position.extend(0.0)),
            ChildOf(parent),
        ))
        .id()
}
