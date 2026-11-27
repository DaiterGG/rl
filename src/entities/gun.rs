use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GunKind {
    //todo: Add supported gun kinds.
}

#[derive(Component)]
pub struct Gun {
    pub kind: GunKind,
}

pub fn spawn(commands: &mut Commands, kind: GunKind, position: Vec2) -> Entity {
    commands
        .spawn((
            Gun { kind },
            Transform::from_translation(position.extend(0.0)),
        ))
        .id()
}
