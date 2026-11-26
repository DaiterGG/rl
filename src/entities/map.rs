use bevy::prelude::*;

#[derive(Component)]
pub struct Map;

pub fn init(commands: &mut Commands) {
    commands.spawn(Map);
}
