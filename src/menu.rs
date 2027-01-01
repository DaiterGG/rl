use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button},
};

use crate::game_state::GameState;

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct StartButton;

pub fn spawn_menu(mut commands: Commands) {
    commands.spawn((
        Name::new("menu"),
        MenuRoot,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![(
            Button,
            StartButton,
            Node {
                width: Val::Px(180.0),
                height: Val::Px(60.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.15, 0.25, 0.4)),
            children![(
                Text::new("Resume"),
                TextFont::from_font_size(24.0),
                TextColor(Color::WHITE)
            )]
        )],
    ));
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

pub fn despawn_menu(mut commands: Commands, menus: Query<Entity, With<MenuRoot>>) {
    for menu in &menus {
        commands.entity(menu).despawn();
    }
}
