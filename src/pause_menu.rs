use bevy::{prelude::*, ui_widgets::Activate};

use crate::{
    game_state::{GameState, PauseCombatState},
    input_events::{InputAction, InputPhase, InputTransition},
    menu::{spawn_menu_button, spawn_menu_root},
};

#[derive(Component)]
pub struct ResumeButton;

#[derive(Component)]
pub struct MainMenuButton;

pub fn spawn_pause_menu(mut commands: Commands) {
    let menu = spawn_menu_root(&mut commands, "pause_menu");
    commands
        .entity(menu)
        .insert(DespawnOnExit(PauseCombatState::PauseCombat));
    commands.entity(menu).with_children(|menu| {
        spawn_menu_button(menu, ResumeButton, "Resume");
        spawn_menu_button(menu, MainMenuButton, "Main Menu");
    });
}

pub fn on_resume_button_activated(
    activate: On<Activate>,
    resume_buttons: Query<(), With<ResumeButton>>,
    mut next_pause_state: ResMut<NextState<PauseCombatState>>,
) {
    if resume_buttons.get(activate.entity).is_err() {
        return;
    }

    next_pause_state.set(PauseCombatState::LiveCombat);
}

pub fn on_main_menu_button_activated(
    activate: On<Activate>,
    main_menu_buttons: Query<(), With<MainMenuButton>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if main_menu_buttons.get(activate.entity).is_err() {
        return;
    }

    next_state.set(GameState::MainMenu);
}

pub fn toggle_pause_menu_on_input(
    transition: On<InputTransition>,
    current_state: Res<State<GameState>>,
    pause_state: Option<Res<State<PauseCombatState>>>,
    mut next_state: ResMut<NextState<PauseCombatState>>,
) {
    if transition.action != InputAction::OpenPauseMenu || transition.phase != InputPhase::Pressed {
        return;
    }

    if *current_state.get() != GameState::GameCombat {
        return;
    }

    let Some(pause_state) = pause_state else {
        return;
    };

    let target_state = match *pause_state.get() {
        PauseCombatState::LiveCombat => PauseCombatState::PauseCombat,
        PauseCombatState::PauseCombat => PauseCombatState::LiveCombat,
    };
    next_state.set(target_state);
}
