use bevy::{
    input::mouse::{MouseMotion, MouseWheel},
    input_focus::{
        InputFocus,
        tab_navigation::{TabGroup, TabIndex, TabNavigationPlugin},
    },
    picking::hover::Hovered,
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui::Pressed,
    ui_widgets::{Activate, Button, TextInput},
};

use crate::{
    debug::{DebugScreen, DebugScreenButton, DebugUi},
    player::Player,
    tuning::{TuningId, TuningValues},
    velocity::Velocity,
};

use super::spawn_debug_screen_tabs;

const TUNING_ENTRIES: [(TuningId, &str, &str); 3] = [
    (TuningId::PlayerSpeed, "Player speed", "player_speed"),
    (TuningId::PlayerHealth, "Player health", "player_health"),
    (
        TuningId::CameraViewportWidth,
        "Camera viewport width",
        "camera_viewport_width",
    ),
];

pub struct TuningUiPlugin;

impl Plugin for TuningUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(super::view_ui::ViewUiPlugin);
        app.init_resource::<DragState>()
            .add_plugins(TabNavigationPlugin)
            .add_systems(Startup, spawn_tuning_panel)
            .add_systems(
                Update,
                (
                    sync_panel_visibility,
                    update_entries,
                    drag_values,
                    update_hitbox_toggle,
                    update_player_wall_collision_toggle,
                    update_player_velocity,
                    update_debug_screen_buttons,
                ),
            )
            .add_observer(switch_debug_screen_on_activate)
            .add_observer(toggle_hitboxes_on_activate)
            .add_observer(toggle_player_wall_collision_on_activate);

        #[cfg(not(target_arch = "wasm32"))]
        app.add_observer(save_tuning_on_activate);
    }
}

#[derive(Component)]
struct TuningPanel;

#[derive(Component)]
struct DebugControlsPanel;

#[derive(Component)]
struct PlayerVelocityReadout;

#[derive(Component)]
struct SearchInput;

#[derive(Component)]
struct TuningEntry {
    label: &'static str,
    key: &'static str,
}

#[derive(Component)]
struct TuningDragField(TuningId);

#[derive(Component)]
struct TuningValueInput(TuningId);

#[derive(Component)]
struct HitboxToggleButton;

#[derive(Component)]
struct HitboxToggleLabel;

#[derive(Component)]
struct PlayerWallCollisionToggleButton;

#[derive(Component)]
struct PlayerWallCollisionToggleLabel;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Component)]
struct SaveTuningButton;

#[derive(Resource, Default)]
struct DragState {
    active: Option<TuningId>,
    previous_cursor: Option<Vec2>,
}

const CURSOR_WRAP_MARGIN: f32 = 2.0;
const DRAG_VALUE_PER_PIXEL_PER_SECOND: f32 = 0.0001;
const DRAG_VALUE_PER_SCREEN_PER_SECOND: f32 = 10_000.0;

fn spawn_tuning_panel(mut commands: Commands, tuning: Res<TuningValues>) {
    commands
        .spawn((
            TuningPanel,
            GlobalZIndex(100),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(6.0),
                top: Val::Px(6.0),
                width: Val::Px(300.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                display: Display::None,
                ..default()
            },
            TabGroup::default(),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("Tune"),
                TextFont::from_font_size(14.0),
                TextColor(Color::WHITE),
            ));
            spawn_debug_screen_tabs(panel);

            panel
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(24.0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|search_row| {
                    search_row.spawn((
                        Text::new("Find"),
                        TextFont::from_font_size(11.0),
                        TextColor(Color::srgb(0.75, 0.78, 0.84)),
                    ));
                    search_row.spawn((
                        SearchInput,
                        TextInput,
                        EditableText::new(""),
                        TextCursorStyle::default(),
                        TabIndex(0),
                        TextFont::from_font_size(12.0),
                        TextColor(Color::WHITE),
                        Node {
                            flex_grow: 1.0,
                            height: Val::Px(22.0),
                            padding: UiRect::horizontal(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.12, 0.14, 0.19, 0.8)),
                    ));
                });

            for (index, (id, label, key)) in TUNING_ENTRIES.into_iter().enumerate() {
                panel
                    .spawn((
                        TuningEntry { label, key },
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(27.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(4.0),
                            padding: UiRect::horizontal(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.08, 0.09, 0.12, 0.78)),
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Text::new(label),
                            TextFont::from_font_size(11.0),
                            TextColor(Color::WHITE),
                            Node {
                                flex_grow: 1.0,
                                min_width: Val::Px(0.0),
                                ..default()
                            },
                        ));

                        row.spawn((
                            TuningValueInput(id),
                            TextInput,
                            EditableText::new(tuning.get(id).to_string()),
                            TextCursorStyle::default(),
                            TabIndex(index as i32 + 1),
                            TextFont::from_font_size(11.0),
                            TextColor(Color::WHITE),
                            Node {
                                width: Val::Px(68.0),
                                height: Val::Px(22.0),
                                padding: UiRect::horizontal(Val::Px(3.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.12, 0.14, 0.19, 0.8)),
                        ));

                        row.spawn((
                            Button,
                            Hovered::default(),
                            TuningDragField(id),
                            Node {
                                width: Val::Px(22.0),
                                height: Val::Px(22.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.2, 0.22, 0.28, 0.9)),
                            children![(
                                Text::new("<>"),
                                TextFont::from_font_size(10.0),
                                TextColor(Color::WHITE),
                            )],
                        ));

                        #[cfg(not(target_arch = "wasm32"))]
                        row.spawn((
                            Button,
                            Hovered::default(),
                            SaveTuningButton,
                            Node {
                                min_width: Val::Px(30.0),
                                height: Val::Px(22.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                padding: UiRect::horizontal(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.16, 0.32, 0.22)),
                            children![(
                                Text::new("Save"),
                                TextFont::from_font_size(9.0),
                                TextColor(Color::WHITE),
                            )],
                        ));
                    });
            }
        });

    commands
        .spawn((
            DebugControlsPanel,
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
                Text::new("Debug"),
                TextFont::from_font_size(14.0),
                TextColor(Color::WHITE),
            ));
            spawn_debug_screen_tabs(panel);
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

fn sync_panel_visibility(
    debug_ui: Res<DebugUi>,
    mut tuning_panels: Query<&mut Node, (With<TuningPanel>, Without<DebugControlsPanel>)>,
    mut debug_panels: Query<&mut Node, (With<DebugControlsPanel>, Without<TuningPanel>)>,
    mut input_focus: ResMut<InputFocus>,
) {
    for mut node in &mut tuning_panels {
        let display = if debug_ui.panel_open && debug_ui.screen == DebugScreen::Tuning {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
            if display == Display::None {
                input_focus.clear();
            }
        }
    }

    for mut node in &mut debug_panels {
        let display = if debug_ui.panel_open && debug_ui.screen == DebugScreen::Controls {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
}

fn update_entries(
    search_inputs: Query<&EditableText, (With<SearchInput>, Without<TuningValueInput>)>,
    input_focus: Res<InputFocus>,
    mut tuning: ResMut<TuningValues>,
    mut entries: Query<(&TuningEntry, &mut Node)>,
    mut value_inputs: Query<(Entity, &TuningValueInput, &mut EditableText), Without<SearchInput>>,
) {
    let search = search_inputs
        .single()
        .expect("The tuning panel must have one search field")
        .value()
        .to_string()
        .to_lowercase();

    for (entry, mut node) in &mut entries {
        let matches = entry.label.to_lowercase().contains(&search)
            || entry.key.to_lowercase().contains(&search);
        node.display = if matches {
            Display::Flex
        } else {
            Display::None
        };
    }

    for (entity, input, mut editable_text) in &mut value_inputs {
        if input_focus.get() == Some(entity) {
            if let Ok(value) = editable_text.value().to_string().parse::<f32>()
                && value.is_finite()
            {
                tuning.set(input.0, value);
            }
        } else {
            let value = tuning.get(input.0).to_string();
            if editable_text.value().to_string() != value {
                editable_text.editor.set_text(&value);
            }
        }
    }
}

fn drag_values(
    debug_ui: Res<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut windows: Query<&mut Window>,
    time: Res<Time>,
    fields: Query<(&Hovered, Has<Pressed>, &TuningDragField)>,
    mut input_focus: ResMut<InputFocus>,
    mut drag: ResMut<DragState>,
    mut tuning: ResMut<TuningValues>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    let motion_delta = mouse_motion
        .read()
        .fold(Vec2::ZERO, |delta, motion| delta + motion.delta);
    #[cfg(target_arch = "wasm32")]
    let _ = mouse_motion.read().count();

    let Some(mut window) = windows.iter_mut().next() else {
        drag.active = None;
        drag.previous_cursor = None;
        return;
    };

    if !debug_ui.panel_open || debug_ui.screen != DebugScreen::Tuning {
        finish_drag(&mut drag);
        return;
    }

    let cursor = window.cursor_position();

    if mouse.just_pressed(MouseButton::Left) {
        drag.active = fields
            .iter()
            .find(|(hovered, pressed, _)| hovered.get() || *pressed)
            .map(|(_, _, field)| field.0);
        if drag.active.is_some() {
            input_focus.clear();
        }
        drag.previous_cursor = cursor;
    }

    if mouse.pressed(MouseButton::Left)
        && !mouse.just_pressed(MouseButton::Left)
        && let (Some(id), Some(previous_cursor)) = (drag.active, drag.previous_cursor)
    {
        #[cfg(not(target_arch = "wasm32"))]
        let delta = motion_delta / window.scale_factor();
        #[cfg(target_arch = "wasm32")]
        let delta = cursor.map_or(Vec2::ZERO, |cursor| cursor - previous_cursor);
        let cursor = previous_cursor + delta;
        let delta_x = delta.x;
        if delta_x != 0.0 {
            let value =
                tuning.get(id) + drag_value_delta(delta_x, time.delta_secs(), window.width());
            tuning.set(id, value);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(wrapped_cursor) = wrap_cursor_at_horizontal_edge(cursor, window.width()) {
            window.set_cursor_position(Some(wrapped_cursor));
            drag.previous_cursor = Some(wrapped_cursor);
        } else {
            drag.previous_cursor = Some(cursor);
        }
        #[cfg(target_arch = "wasm32")]
        {
            drag.previous_cursor = Some(cursor);
        }
    }

    if mouse.just_released(MouseButton::Left) {
        finish_drag(&mut drag);
    }
}

fn drag_value_delta(delta_x: f32, elapsed_secs: f32, screen_width: f32) -> f32 {
    let elapsed_secs = elapsed_secs.max(0.001);
    let speed = delta_x.abs() / elapsed_secs;
    let screen_width = screen_width.max(2.0);
    let exponent = (DRAG_VALUE_PER_SCREEN_PER_SECOND / DRAG_VALUE_PER_PIXEL_PER_SECOND).ln()
        / screen_width.ln();

    delta_x.signum() * DRAG_VALUE_PER_PIXEL_PER_SECOND * speed.powf(exponent) * elapsed_secs
}

fn finish_drag(drag: &mut DragState) {
    drag.active = None;
    drag.previous_cursor = None;
}

#[cfg(not(target_arch = "wasm32"))]
fn wrap_cursor_at_horizontal_edge(cursor: Vec2, window_width: f32) -> Option<Vec2> {
    let wrap_span = window_width - CURSOR_WRAP_MARGIN * 2.0;
    if wrap_span <= 0.0 {
        return None;
    }

    if cursor.x <= CURSOR_WRAP_MARGIN || cursor.x >= window_width - CURSOR_WRAP_MARGIN {
        Some(Vec2::new(
            CURSOR_WRAP_MARGIN + (cursor.x - CURSOR_WRAP_MARGIN).rem_euclid(wrap_span),
            cursor.y,
        ))
    } else {
        None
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
        node.display = display;
        if text.0 != velocity_text {
            text.0.clone_from(&velocity_text);
        }
    }
}

fn update_debug_screen_buttons(
    debug_ui: Res<DebugUi>,
    mut buttons: Query<(&DebugScreenButton, &mut BackgroundColor)>,
) {
    for (button, mut background) in &mut buttons {
        let color = if button.0 == debug_ui.screen {
            Color::srgb(0.16, 0.42, 0.22)
        } else {
            Color::srgb(0.2, 0.2, 0.24)
        };
        if background.0 != color {
            background.0 = color;
        }
    }
}

fn switch_debug_screen_on_activate(
    activate: On<Activate>,
    buttons: Query<&DebugScreenButton>,
    mut debug_ui: ResMut<DebugUi>,
) {
    if let Ok(button) = buttons.get(activate.entity) {
        debug_ui.screen = button.0;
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

#[cfg(not(target_arch = "wasm32"))]
fn save_tuning_on_activate(
    activate: On<Activate>,
    save_buttons: Query<(), With<SaveTuningButton>>,
    tuning: Res<TuningValues>,
) {
    if save_buttons.get(activate.entity).is_ok()
        && let Err(error) = tuning.save_pending_file()
    {
        error!("Could not save tuning values: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_sensitivity_matches_slow_and_screen_per_second_targets() {
        let screen_width = 1920.0;
        assert!((drag_value_delta(1.0, 1.0, screen_width) - 0.0001).abs() < 0.000001);
        assert!((drag_value_delta(screen_width, 1.0, screen_width) - 10_000.0).abs() < 0.1);
        assert!((drag_value_delta(-screen_width, 1.0, screen_width) + 10_000.0).abs() < 0.1);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn cursor_wraps_between_horizontal_window_edges() {
        assert_eq!(
            wrap_cursor_at_horizontal_edge(Vec2::new(0.0, 20.0), 800.0),
            Some(Vec2::new(796.0, 20.0))
        );
        assert_eq!(
            wrap_cursor_at_horizontal_edge(Vec2::new(800.0, 20.0), 800.0),
            Some(Vec2::new(4.0, 20.0))
        );
        assert_eq!(
            wrap_cursor_at_horizontal_edge(Vec2::new(-4.0, 20.0), 800.0),
            Some(Vec2::new(792.0, 20.0))
        );
        assert_eq!(
            wrap_cursor_at_horizontal_edge(Vec2::new(400.0, 20.0), 800.0),
            None
        );
        assert_eq!(
            wrap_cursor_at_horizontal_edge(Vec2::new(1.0, 20.0), 4.0),
            None
        );
    }

    #[test]
    fn panel_visibility_systems_initialize_with_disjoint_nodes() {
        let mut app = App::new();
        app.init_resource::<DebugUi>()
            .init_resource::<TuningValues>()
            .init_resource::<InputFocus>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<Time>()
            .add_message::<MouseMotion>()
            .add_message::<MouseWheel>()
            .add_plugins(TuningUiPlugin);

        app.update();
    }
}
