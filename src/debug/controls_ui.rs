use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{Activate, Button},
};

use crate::{
    debug::{DebugScreen, DebugUi},
    player::Player,
    velocity::Velocity,
};

pub struct ControlsUiPlugin;

impl Plugin for ControlsUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_controls_panel)
            .add_systems(
                Update,
                (
                    sync_controls_panel_visibility,
                    update_hitbox_toggle,
                    update_player_wall_collision_toggle,
                    update_player_velocity,
                ),
            )
            .add_observer(toggle_hitboxes_on_activate)
            .add_observer(toggle_player_wall_collision_on_activate);
    }
}

#[derive(Component)]
struct ControlsPanel;

#[derive(Component)]
struct PlayerVelocityReadout;

#[derive(Component)]
struct HitboxToggleButton;

#[derive(Component)]
struct HitboxToggleLabel;

#[derive(Component)]
struct PlayerWallCollisionToggleButton;

#[derive(Component)]
struct PlayerWallCollisionToggleLabel;

fn spawn_controls_panel(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Debug Controls Panel"),
            ControlsPanel,
            GlobalZIndex(100),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(6.0),
                top: Val::Px(6.0),
                width: Val::Px(132.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|panel| {
            panel.spawn((
                Name::new("Debug Panel Heading"),
                Text::new("Debug"),
                TextFont::from_font_size(14.0),
                TextColor(Color::WHITE),
            ));
            panel.spawn((
                Name::new("Hitbox Toggle"),
                Button,
                Hovered::default(),
                HitboxToggleButton,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(24.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.16, 0.32, 0.22)),
                children![(
                    Name::new("Hitbox Toggle Label"),
                    Text::new("Hitboxes: Off"),
                    HitboxToggleLabel,
                    TextFont::from_font_size(11.0),
                    TextColor(Color::WHITE),
                )],
            ));
            panel.spawn((
                Name::new("Player Wall Collision Toggle"),
                Button,
                Hovered::default(),
                PlayerWallCollisionToggleButton,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(24.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.16, 0.32, 0.22)),
                children![(
                    Name::new("Player Wall Collision Toggle Label"),
                    Text::new("Player Walls: On"),
                    PlayerWallCollisionToggleLabel,
                    TextFont::from_font_size(11.0),
                    TextColor(Color::WHITE),
                )],
            ));
        });

    commands.spawn((
        Name::new("Player Velocity Readout"),
        PlayerVelocityReadout,
        GlobalZIndex(100),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Px(6.0),
            width: Val::Px(240.0),
            height: Val::Px(22.0),
            margin: UiRect::left(Val::Px(-120.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            display: Display::None,
            ..default()
        },
        Text::new("Player velocity: --"),
        TextFont::from_font_size(12.0),
        TextColor(Color::WHITE),
        Pickable::IGNORE,
    ));
}

fn sync_controls_panel_visibility(
    debug_ui: Res<DebugUi>,
    mut panels: Query<&mut Node, With<ControlsPanel>>,
) {
    let display = if debug_ui.panel_open && debug_ui.screen == DebugScreen::Original {
        Display::Flex
    } else {
        Display::None
    };

    for mut node in &mut panels {
        if node.display != display {
            node.display = display;
        }
    }
}

fn update_hitbox_toggle(
    debug_ui: Res<DebugUi>,
    mut labels: Query<&mut Text, With<HitboxToggleLabel>>,
    mut buttons: Query<&mut BackgroundColor, With<HitboxToggleButton>>,
) {
    let (label, color) = if debug_ui.hitboxes_enabled {
        ("Hitboxes: On", Color::srgb(0.16, 0.42, 0.22))
    } else {
        ("Hitboxes: Off", Color::srgb(0.2, 0.2, 0.24))
    };

    for mut text in &mut labels {
        if text.0 != label {
            text.0 = label.to_owned();
        }
    }
    for mut background in &mut buttons {
        if background.0 != color {
            background.0 = color;
        }
    }
}

fn update_player_wall_collision_toggle(
    debug_ui: Res<DebugUi>,
    mut labels: Query<&mut Text, With<PlayerWallCollisionToggleLabel>>,
    mut buttons: Query<&mut BackgroundColor, With<PlayerWallCollisionToggleButton>>,
) {
    let (label, color) = if debug_ui.player_wall_collision_enabled {
        ("Player Walls: On", Color::srgb(0.16, 0.42, 0.22))
    } else {
        ("Player Walls: Off", Color::srgb(0.2, 0.2, 0.24))
    };

    for mut text in &mut labels {
        if text.0 != label {
            text.0 = label.to_owned();
        }
    }
    for mut background in &mut buttons {
        if background.0 != color {
            background.0 = color;
        }
    }
}

fn update_player_velocity(
    debug_ui: Res<DebugUi>,
    players: Query<&Velocity, With<Player>>,
    mut readouts: Query<(&mut Node, &mut Text), With<PlayerVelocityReadout>>,
) {
    let display = if debug_ui.panel_open && debug_ui.screen == DebugScreen::Original {
        Display::Flex
    } else {
        Display::None
    };
    let velocity_text = players.single().map_or_else(
        |_| "Player velocity: unavailable".to_owned(),
        |velocity| {
            format!(
                "Player velocity: x {:.2}, y {:.2}",
                velocity.0.x, velocity.0.y
            )
        },
    );

    for (mut node, mut text) in &mut readouts {
        if node.display != display {
            node.display = display;
        }
        if text.0 != velocity_text {
            text.0.clone_from(&velocity_text);
        }
    }
}

fn toggle_hitboxes_on_activate(
    activate: On<Activate>,
    buttons: Query<(), With<HitboxToggleButton>>,
    mut debug_ui: ResMut<DebugUi>,
) {
    if buttons.get(activate.entity).is_ok() {
        debug_ui.hitboxes_enabled = !debug_ui.hitboxes_enabled;
    }
}

fn toggle_player_wall_collision_on_activate(
    activate: On<Activate>,
    buttons: Query<(), With<PlayerWallCollisionToggleButton>>,
    mut debug_ui: ResMut<DebugUi>,
) {
    if buttons.get(activate.entity).is_ok() {
        debug_ui.player_wall_collision_enabled = !debug_ui.player_wall_collision_enabled;
    }
}
