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

use super::spawn_debug_screen_tabs;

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
                    update_debug_view_controls,
                    update_player_velocity,
                ),
            )
            .add_observer(toggle_hitboxes_on_activate)
            .add_observer(toggle_player_wall_collision_on_activate)
            .add_observer(toggle_time_on_activate)
            .add_observer(toggle_cursor_zoom_on_activate)
            .add_observer(zoom_camera_on_activate);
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

#[derive(Component)]
struct TimeToggleButton;

#[derive(Component)]
struct TimeToggleLabel;

#[derive(Component)]
struct CursorZoomToggleButton;

#[derive(Component)]
struct CursorZoomToggleLabel;

#[derive(Component)]
struct ZoomInButton;

#[derive(Component)]
struct ZoomOutButton;

fn spawn_controls_panel(mut commands: Commands) {
    commands
        .spawn((ControlsPanel, GlobalZIndex(100), super::debug_panel_node()))
        .with_children(|panel| {
            panel.spawn((
                Text::new("Debug"),
                TextFont::from_font_size(14.0),
                TextColor(Color::WHITE),
            ));
            spawn_debug_screen_tabs(panel);
            panel.spawn((
                Button,
                Hovered::default(),
                TimeToggleButton,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(26.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.2, 0.24)),
                children![(
                    Text::new("Time: Running"),
                    TimeToggleLabel,
                    TextFont::from_font_size(11.0),
                    TextColor(Color::WHITE),
                )],
            ));
            panel.spawn((
                Button,
                Hovered::default(),
                CursorZoomToggleButton,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(26.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.2, 0.24)),
                children![(
                    Text::new("Wheel Zoom: Off"),
                    CursorZoomToggleLabel,
                    TextFont::from_font_size(11.0),
                    TextColor(Color::WHITE),
                )],
            ));
            panel
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|zoom_buttons| {
                    zoom_buttons.spawn((
                        Button,
                        Hovered::default(),
                        ZoomOutButton,
                        Node {
                            flex_grow: 1.0,
                            height: Val::Px(26.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.2, 0.2, 0.24)),
                        children![(
                            Text::new("Zoom -"),
                            TextFont::from_font_size(11.0),
                            TextColor(Color::WHITE),
                        )],
                    ));
                    zoom_buttons.spawn((
                        Button,
                        Hovered::default(),
                        ZoomInButton,
                        Node {
                            flex_grow: 1.0,
                            height: Val::Px(26.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.2, 0.2, 0.24)),
                        children![(
                            Text::new("Zoom +"),
                            TextFont::from_font_size(11.0),
                            TextColor(Color::WHITE),
                        )],
                    ));
                });
            panel.spawn((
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
                    Text::new("Hitboxes: Off"),
                    HitboxToggleLabel,
                    TextFont::from_font_size(11.0),
                    TextColor(Color::WHITE),
                )],
            ));
            panel.spawn((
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
                    Text::new("Player Walls: On"),
                    PlayerWallCollisionToggleLabel,
                    TextFont::from_font_size(11.0),
                    TextColor(Color::WHITE),
                )],
            ));
        });

    commands.spawn((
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
    let display = if debug_ui.panel_open && debug_ui.screen == DebugScreen::Controls {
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

fn update_debug_view_controls(
    debug_ui: Res<DebugUi>,
    time: Res<Time<Virtual>>,
    mut time_labels: Query<&mut Text, With<TimeToggleLabel>>,
    mut time_buttons: Query<&mut BackgroundColor, With<TimeToggleButton>>,
    mut zoom_labels: Query<&mut Text, (With<CursorZoomToggleLabel>, Without<TimeToggleLabel>)>,
    mut zoom_buttons: Query<
        &mut BackgroundColor,
        (With<CursorZoomToggleButton>, Without<TimeToggleButton>),
    >,
) {
    let (time_label, time_color) = if time.is_paused() {
        ("Time: Paused", Color::srgb(0.48, 0.22, 0.18))
    } else {
        ("Time: Running", Color::srgb(0.16, 0.42, 0.22))
    };
    for mut label in &mut time_labels {
        if label.0 != time_label {
            label.0 = time_label.to_owned();
        }
    }
    for mut background in &mut time_buttons {
        if background.0 != time_color {
            background.0 = time_color;
        }
    }

    let (zoom_label, zoom_color) = if debug_ui.cursor_zoom_enabled {
        ("Wheel Zoom: On", Color::srgb(0.16, 0.42, 0.22))
    } else {
        ("Wheel Zoom: Off", Color::srgb(0.2, 0.2, 0.24))
    };
    for mut label in &mut zoom_labels {
        if label.0 != zoom_label {
            label.0 = zoom_label.to_owned();
        }
    }
    for mut background in &mut zoom_buttons {
        if background.0 != zoom_color {
            background.0 = zoom_color;
        }
    }
}

fn update_player_velocity(
    debug_ui: Res<DebugUi>,
    players: Query<&Velocity, With<Player>>,
    mut readouts: Query<(&mut Node, &mut Text), With<PlayerVelocityReadout>>,
) {
    let display = if debug_ui.panel_open && debug_ui.screen == DebugScreen::Controls {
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

fn toggle_time_on_activate(
    activate: On<Activate>,
    buttons: Query<(), With<TimeToggleButton>>,
    mut time: ResMut<Time<Virtual>>,
) {
    if buttons.get(activate.entity).is_ok() {
        time.toggle();
    }
}

fn toggle_cursor_zoom_on_activate(
    activate: On<Activate>,
    buttons: Query<(), With<CursorZoomToggleButton>>,
    mut debug_ui: ResMut<DebugUi>,
) {
    if buttons.get(activate.entity).is_ok() {
        debug_ui.cursor_zoom_enabled = !debug_ui.cursor_zoom_enabled;
    }
}

fn zoom_camera_on_activate(
    activate: On<Activate>,
    zoom_in_buttons: Query<(), With<ZoomInButton>>,
    zoom_out_buttons: Query<(), With<ZoomOutButton>>,
    mut cameras: Query<&mut Projection, With<Camera2d>>,
) {
    let zoom_amount = if zoom_in_buttons.get(activate.entity).is_ok() {
        1.0
    } else if zoom_out_buttons.get(activate.entity).is_ok() {
        -1.0
    } else {
        return;
    };

    for mut projection in &mut cameras {
        super::view_ui::adjust_camera_zoom(&mut projection, zoom_amount);
    }
}
