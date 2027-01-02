use bevy::{
    input::mouse::MouseMotion,
    input_focus::{
        InputFocus,
        tab_navigation::{TabGroup, TabIndex, TabNavigationPlugin},
    },
    picking::hover::Hovered,
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui::Pressed,
    ui_widgets::TextInput,
};

use crate::{
    debug::{DebugScreen, DebugUi},
    tuning::{TuningId, TuningValues},
};

use super::{
    spawn_debug_screen_tabs,
    tuning_controls::{
        FloatTuningDragHandle, FloatTuningEntry, FloatTuningInput, SearchableTuningEntry,
        drag_value_delta, spawn_float_tuning_control,
    },
};

#[cfg(not(target_arch = "wasm32"))]
use super::tuning_controls::save_tuning_on_activate;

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
        app.init_resource::<DragState>()
            .add_plugins(TabNavigationPlugin)
            .add_systems(Startup, spawn_tuning_panel)
            .add_systems(Update, (sync_panel_visibility, update_entries, drag_values));

        #[cfg(not(target_arch = "wasm32"))]
        app.add_observer(save_tuning_on_activate);
    }
}

#[derive(Component)]
struct TuningPanel;

#[derive(Component)]
struct SearchInput;

#[derive(Resource, Default)]
struct DragState {
    active: Option<TuningId>,
    previous_cursor: Option<Vec2>,
}

const CURSOR_WRAP_MARGIN: f32 = 2.0;
fn spawn_tuning_panel(mut commands: Commands, tuning: Res<TuningValues>) {
    commands
        .spawn((
            Name::new("Tuning Panel"),
            TuningPanel,
            GlobalZIndex(100),
            super::debug_tab_panel_node(),
            TabGroup::default(),
        ))
        .with_children(|panel| {
            panel.spawn((
                Name::new("Tuning Panel Heading"),
                Text::new("Tune"),
                TextFont::from_font_size(14.0),
                TextColor(Color::WHITE),
            ));
            spawn_debug_screen_tabs(panel);

            panel
                .spawn((
                    Name::new("Tuning Search Row"),
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(24.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                ))
                .with_children(|search_row| {
                    search_row.spawn((
                        Name::new("Tuning Search Label"),
                        Text::new("Find"),
                        TextFont::from_font_size(11.0),
                        TextColor(Color::srgb(0.75, 0.78, 0.84)),
                    ));
                    search_row.spawn((
                        Name::new("Tuning Search Input"),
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
                spawn_float_tuning_control(
                    panel,
                    id,
                    label,
                    key,
                    true,
                    tuning.get(id),
                    index as i32 + 1,
                );
            }
        });
}

fn sync_panel_visibility(
    debug_ui: Res<DebugUi>,
    mut tuning_panels: Query<&mut Node, With<TuningPanel>>,
    mut input_focus: ResMut<InputFocus>,
) {
    for mut node in &mut tuning_panels {
        let display = if debug_ui.panel_open && debug_ui.screen == DebugScreen::Original {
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
}

fn update_entries(
    search_inputs: Query<&EditableText, (With<SearchInput>, Without<FloatTuningInput>)>,
    input_focus: Res<InputFocus>,
    mut tuning: ResMut<TuningValues>,
    mut entries: Query<(&FloatTuningEntry, &mut Node), With<SearchableTuningEntry>>,
    mut value_inputs: Query<(Entity, &FloatTuningInput, &mut EditableText), Without<SearchInput>>,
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
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mut windows: Query<&mut Window>,
    fields: Query<(&Hovered, Has<Pressed>, &FloatTuningDragHandle)>,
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

    if !debug_ui.panel_open || debug_ui.screen != DebugScreen::Original {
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
            let shift_pressed =
                keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
            let control_pressed =
                keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
            let value = tuning.get(id) + drag_value_delta(delta_x, shift_pressed, control_pressed);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_delta_is_distance_based_with_modifier_sensitivity() {
        assert_eq!(drag_value_delta(100.0, false, false), 1.0);
        assert_eq!(drag_value_delta(100.0, true, false), 0.1);
        assert_eq!(drag_value_delta(100.0, false, true), 10.0);
        assert_eq!(drag_value_delta(100.0, true, true), 1.0);
        assert_eq!(drag_value_delta(-100.0, false, false), -1.0);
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
    fn tuning_panel_initializes() {
        let mut app = App::new();
        app.init_resource::<DebugUi>()
            .init_resource::<TuningValues>()
            .init_resource::<InputFocus>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Time>()
            .add_message::<MouseMotion>()
            .add_plugins(TuningUiPlugin);

        app.update();
    }
}
