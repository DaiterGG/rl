use bevy::{
    input_focus::{InputFocus, tab_navigation::TabIndex},
    picking::hover::Hovered,
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui_widgets::{Activate, Button, TextInput},
};

use crate::tuning::TuningId;

use super::{DebugScreen, DebugUi};

#[derive(Component)]
pub(super) struct FloatTuningInput(pub TuningId);

#[derive(Component)]
pub(super) struct FloatTuningDragHandle(pub TuningId);

#[derive(Component)]
pub(super) struct FloatTuningEntry {
    pub label: &'static str,
    pub key: &'static str,
}

#[derive(Component)]
pub(super) struct SearchableTuningEntry;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Component)]
pub(super) struct SaveTuningButton;

pub(super) fn spawn_float_tuning_control(
    parent: &mut ChildSpawnerCommands<'_>,
    id: TuningId,
    label: &'static str,
    key: &'static str,
    searchable: bool,
    value: f32,
    tab_index: i32,
) {
    let mut entry = parent.spawn((
        FloatTuningEntry { label, key },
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
    ));
    if searchable {
        entry.insert(SearchableTuningEntry);
    }

    entry.with_children(|row| {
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
            FloatTuningInput(id),
            TextInput,
            EditableText::new(value.to_string()),
            TextCursorStyle::default(),
            TabIndex(tab_index),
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
            FloatTuningDragHandle(id),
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

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn save_tuning_on_activate(
    activate: On<Activate>,
    save_buttons: Query<(), With<SaveTuningButton>>,
    tuning: Res<crate::tuning::TuningValues>,
) {
    if save_buttons.get(activate.entity).is_ok()
        && let Err(error) = tuning.save_pending_file()
    {
        error!("Could not save tuning values: {error}");
    }
}

pub(super) fn update_float_tuning_inputs(
    debug_ui: Res<DebugUi>,
    mut input_focus_mut: ResMut<InputFocus>,
    mut tuning: ResMut<crate::tuning::TuningValues>,
    mut inputs: Query<(Entity, &FloatTuningInput, &mut EditableText)>,
) {
    let editor_visible = debug_ui.panel_open
        && debug_ui.screen == DebugScreen::View
        && debug_ui.player_animation_edit_enabled;
    if !editor_visible
        && let Some(focused) = input_focus_mut.get()
        && inputs.contains(focused)
    {
        input_focus_mut.clear();
    }

    for (entity, input, mut editable_text) in &mut inputs {
        if editor_visible && input_focus_mut.get() == Some(entity) {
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

pub(super) fn drag_value_delta(delta_x: f32, elapsed_secs: f32, screen_width: f32) -> f32 {
    const DRAG_VALUE_PER_PIXEL_PER_SECOND: f32 = 0.0001;
    const DRAG_VALUE_PER_SCREEN_PER_SECOND: f32 = 10_000.0;

    let elapsed_secs = elapsed_secs.max(0.001);
    let speed = delta_x.abs() / elapsed_secs;
    let screen_width = screen_width.max(2.0);
    let exponent = (DRAG_VALUE_PER_SCREEN_PER_SECOND / DRAG_VALUE_PER_PIXEL_PER_SECOND).ln()
        / screen_width.ln();

    delta_x.signum() * DRAG_VALUE_PER_PIXEL_PER_SECOND * speed.powf(exponent) * elapsed_secs
}
