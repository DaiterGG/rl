use bevy::{
    input_focus::InputFocus,
    picking::hover::Hovered,
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui::Pressed,
    ui_widgets::{Activate, Button, TextInput},
};

use crate::{
    debug_ui::DebugUi,
    tuning::{TuningId, TuningValues},
};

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

#[derive(Component)]
struct TuningEntry {
    label: &'static str,
    key: &'static str,
}

#[derive(Component)]
struct TuningDragField(TuningId);

#[derive(Component)]
struct TuningValueLabel(TuningId);

#[cfg(not(target_arch = "wasm32"))]
#[derive(Component)]
struct SaveTuningButton;

#[derive(Resource, Default)]
struct DragState {
    active: Option<TuningId>,
    previous_cursor: Option<Vec2>,
}

fn spawn_tuning_panel(mut commands: Commands, tuning: Res<TuningValues>) {
    commands
        .spawn((
            TuningPanel,
            GlobalZIndex(100),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(12.0),
                top: Val::Px(12.0),
                width: Val::Px(350.0),
                height: Val::Percent(96.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                padding: UiRect::all(Val::Px(14.0)),
                overflow: Overflow::scroll_y(),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.05, 0.08, 0.96)),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("Runtime tuning"),
                TextFont::from_font_size(22.0),
                TextColor(Color::WHITE),
            ));

            panel.spawn((
                Text::new("Search values"),
                TextFont::from_font_size(14.0),
                TextColor(Color::srgb(0.75, 0.78, 0.84)),
            ));
            panel.spawn((
                SearchInput,
                TextInput,
                EditableText::new(""),
                TextCursorStyle::default(),
                TextFont::from_font_size(16.0),
                TextColor(Color::WHITE),
                Node {
                    width: Val::Percent(100.0),
                    min_height: Val::Px(38.0),
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.12, 0.14, 0.19)),
            ));

            panel.spawn((
                Text::new("Drag a value field; faster drags make larger steps."),
                TextFont::from_font_size(13.0),
                TextColor(Color::srgb(0.75, 0.78, 0.84)),
            ));

            for (id, label, key) in TUNING_ENTRIES {
                panel
                    .spawn((
                        TuningEntry { label, key },
                        Node {
                            width: Val::Percent(100.0),
                            min_height: Val::Px(48.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Text::new(label),
                            TextFont::from_font_size(15.0),
                            TextColor(Color::WHITE),
                            Node {
                                flex_grow: 1.0,
                                ..default()
                            },
                        ));

                        row.spawn((
                            Button,
                            Hovered::default(),
                            TuningDragField(id),
                            Node {
                                width: Val::Px(108.0),
                                min_height: Val::Px(34.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                padding: UiRect::horizontal(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.12, 0.14, 0.19)),
                            children![(
                                Text::new(tuning.get(id).to_string()),
                                TuningValueLabel(id),
                                TextFont::from_font_size(15.0),
                                TextColor(Color::WHITE),
                            )],
                        ));

                        #[cfg(not(target_arch = "wasm32"))]
                        row.spawn((
                            Button,
                            Hovered::default(),
                            SaveTuningButton,
                            Node {
                                min_width: Val::Px(54.0),
                                min_height: Val::Px(34.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                padding: UiRect::horizontal(Val::Px(6.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.16, 0.32, 0.22)),
                            children![(
                                Text::new("Save"),
                                TextFont::from_font_size(14.0),
                                TextColor(Color::WHITE),
                            )],
                        ));
                    });
            }
        });
}

fn sync_panel_visibility(
    debug_ui: Res<DebugUi>,
    mut panels: Query<&mut Node, With<TuningPanel>>,
    mut input_focus: ResMut<InputFocus>,
) {
    let display = if debug_ui.enabled {
        Display::Flex
    } else {
        Display::None
    };

    for mut node in &mut panels {
        if node.display != display {
            node.display = display;
            if display == Display::None {
                input_focus.clear();
            }
        }
    }
}

fn update_entries(
    search_inputs: Query<&EditableText, With<SearchInput>>,
    tuning: Res<TuningValues>,
    mut entries: Query<(&TuningEntry, &mut Node)>,
    mut value_labels: Query<(&TuningValueLabel, &mut Text)>,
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

    for (label, mut text) in &mut value_labels {
        let value = tuning.get(label.0).to_string();
        if text.0 != value {
            text.0 = value;
        }
    }
}

fn drag_values(
    debug_ui: Res<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    time: Res<Time>,
    fields: Query<(&Hovered, Has<Pressed>, &TuningDragField)>,
    mut drag: ResMut<DragState>,
    mut tuning: ResMut<TuningValues>,
) {
    if !debug_ui.enabled {
        drag.active = None;
        drag.previous_cursor = None;
        return;
    }

    let cursor = windows.iter().next().and_then(Window::cursor_position);

    if mouse.just_pressed(MouseButton::Left) {
        drag.active = fields
            .iter()
            .find(|(hovered, pressed, _)| hovered.get() || *pressed)
            .map(|(_, _, field)| field.0);
        drag.previous_cursor = cursor;
    }

    if mouse.pressed(MouseButton::Left)
        && let (Some(id), Some(cursor), Some(previous_cursor)) =
            (drag.active, cursor, drag.previous_cursor)
    {
        let delta_x = cursor.x - previous_cursor.x;
        if delta_x != 0.0 {
            let speed = delta_x.abs() / time.delta_secs().max(0.001);
            let step_per_pixel = 0.01 * (1.0 + speed / 300.0).clamp(1.0, 20.0);
            let value = tuning.get(id) + delta_x * step_per_pixel;
            tuning.set(id, value);
        }
        drag.previous_cursor = Some(cursor);
    }

    if mouse.just_released(MouseButton::Left) {
        drag.active = None;
        drag.previous_cursor = None;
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
