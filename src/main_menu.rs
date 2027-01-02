use bevy::{prelude::*, ui_widgets::Activate};

use crate::{
    game_state::GameState,
    menu::{spawn_menu_button, spawn_menu_root},
};

#[derive(Component)]
pub struct StartButton;

pub fn spawn_main_menu(mut commands: Commands) {
    let menu = spawn_menu_root(&mut commands, "main_menu");
    commands
        .entity(menu)
        .insert(DespawnOnExit(GameState::MainMenu));
    commands
        .entity(menu)
        .with_children(|menu| spawn_menu_button(menu, StartButton, "Start"));
}

pub fn on_start_button_activated(
    activate: On<Activate>,
    start_buttons: Query<(), With<StartButton>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if start_buttons.get(activate.entity).is_err() {
        return;
    }

    next_state.set(GameState::GameCombat);
}
