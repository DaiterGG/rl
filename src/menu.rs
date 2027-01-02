use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button},
};

use crate::{
    game_state::{GameState, PauseCombatState},
    input_events::{InputAction, InputPhase, InputTransition},
};

#[derive(Component)]
pub struct ResumeButton;

#[derive(Component)]
pub struct MainMenuButton;

pub fn spawn_menu(
    mut commands: Commands,
    current_state: Res<State<GameState>>,
    pause_state: Option<Res<State<PauseCombatState>>>,
) {
    let is_main_menu = *current_state.get() == GameState::MainMenu;
    let is_pause_menu = pause_state
        .as_ref()
        .is_some_and(|state| *state.get() == PauseCombatState::PauseCombat);
    if !is_main_menu && !is_pause_menu {
        return;
    }

    let menu = commands
        .spawn((
            Name::new("menu"),
            GlobalZIndex(200),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .id();

    if is_main_menu {
        commands
            .entity(menu)
            .insert(DespawnOnExit(GameState::MainMenu));
    } else {
        commands
            .entity(menu)
            .insert(DespawnOnExit(PauseCombatState::PauseCombat));
    }

    commands.entity(menu).with_children(|menu| {
        let label = if is_main_menu { "Start" } else { "Resume" };
        spawn_menu_button(menu, ResumeButton, label);
        if is_pause_menu {
            spawn_menu_button(menu, MainMenuButton, "Main Menu");
        }
    });
}

fn spawn_menu_button<T: Component>(
    parent: &mut ChildSpawnerCommands<'_>,
    marker: T,
    label: &'static str,
) {
    parent.spawn((
        Button,
        marker,
        Node {
            width: Val::Px(180.0),
            height: Val::Px(60.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.15, 0.25, 0.4)),
        children![(
            Text::new(label),
            TextFont::from_font_size(24.0),
            TextColor(Color::WHITE)
        )],
    ));
}

pub fn on_resume_button_activated(
    activate: On<Activate>,
    resume_buttons: Query<(), With<ResumeButton>>,
    current_state: Res<State<GameState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut next_pause_state: ResMut<NextState<PauseCombatState>>,
) {
    if resume_buttons.get(activate.entity).is_err() {
        return;
    }

    if *current_state.get() == GameState::MainMenu {
        next_game_state.set(GameState::GameCombat);
    } else {
        next_pause_state.set(PauseCombatState::LiveCombat);
    }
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
