use bevy::prelude::*;

#[derive(Component)]
pub struct Player;

pub fn init(commands: &mut Commands) {
    commands.spawn(Player);
}
