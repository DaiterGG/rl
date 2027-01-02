use bevy::{
    input_focus::{InputFocus, tab_navigation::TabIndex},
    picking::hover::Hovered,
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui_widgets::{Activate, Button, TextInput},
};

#[cfg(not(target_arch = "wasm32"))]
use std::{fs, io, path::Path};

use crate::tuning::{TuningId, TuningValues};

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

#[cfg(not(target_arch = "wasm32"))]
const PENDING_TUNING_FILE: &str = "tuning-pending.json";

#[cfg(not(target_arch = "wasm32"))]
fn write_pending_tuning(path: &Path, tuning: &TuningValues) -> io::Result<()> {
    let entries = [
        (
            TuningId::PlayerSpeed,
            "player_speed",
            crate::tuning::PLAYER_SPEED_DEFAULT,
        ),
        (
            TuningId::PlayerHealth,
            "player_health",
            crate::tuning::PLAYER_HEALTH_DEFAULT,
        ),
        (
            TuningId::CameraViewportWidth,
            "camera_viewport_width",
            crate::tuning::CAMERA_VIEWPORT_WIDTH_DEFAULT,
        ),
        (
            TuningId::PlayerAnimationEccentricity,
            "player_animation_eccentricity",
            crate::tuning::PLAYER_ANIMATION_ECCENTRICITY_DEFAULT,
        ),
        (
            TuningId::PlayerAnimationScale,
            "player_animation_scale",
            crate::tuning::PLAYER_ANIMATION_SCALE_DEFAULT,
        ),
        (
            TuningId::PlayerAnimationOffsetX,
            "player_animation_offset_x",
            crate::tuning::PLAYER_ANIMATION_OFFSET_X_DEFAULT,
        ),
        (
            TuningId::PlayerAnimationOffsetY,
            "player_animation_offset_y",
            crate::tuning::PLAYER_ANIMATION_OFFSET_Y_DEFAULT,
        ),
        (
            TuningId::PlayerAnimationFollowSpeed,
            "player_animation_follow_speed",
            crate::tuning::PLAYER_ANIMATION_FOLLOW_SPEED_DEFAULT,
        ),
    ];

    for (id, _, _) in entries {
        if !tuning.get(id).is_finite() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "tuning values must be finite numbers",
            ));
        }
    }

    let mut pending_entries = Vec::new();
    for (id, key, default) in entries {
        let value = tuning.get(id);
        if value != default {
            pending_entries.push(format!("  \"{key}\": {value}"));
        }
    }

    let contents = if pending_entries.is_empty() {
        String::new()
    } else {
        format!("{{\n{}\n}}\n", pending_entries.join(",\n"))
    };
    fs::write(path, contents)
}

#[cfg(not(target_arch = "wasm32"))]
fn save_pending_tuning(tuning: &TuningValues) -> io::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(PENDING_TUNING_FILE);
    write_pending_tuning(&path, tuning)
}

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
        Name::new(format!("Tuning Entry: {label}")),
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
            Name::new(format!("Tuning Label: {label}")),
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
            Name::new(format!("Tuning Input: {label}")),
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
            Name::new(format!("Tuning Drag Handle: {label}")),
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
                Name::new("Tuning Drag Handle Label"),
                Text::new("<>"),
                TextFont::from_font_size(10.0),
                TextColor(Color::WHITE),
            )],
        ));

        #[cfg(not(target_arch = "wasm32"))]
        row.spawn((
            Name::new(format!("Save Tuning: {label}")),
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
                Name::new("Save Tuning Label"),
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
        && let Err(error) = save_pending_tuning(&tuning)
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

pub(super) fn drag_value_delta(delta_x: f32, shift_pressed: bool, control_pressed: bool) -> f32 {
    const DRAG_VALUE_PER_PIXEL: f32 = 0.01;

    let shift_multiplier = if shift_pressed { 0.1 } else { 1.0 };
    let control_multiplier = if control_pressed { 10.0 } else { 1.0 };
    delta_x * DRAG_VALUE_PER_PIXEL * shift_multiplier * control_multiplier
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn saves_animation_values_to_the_pending_tuning_file() {
        let path = std::env::temp_dir().join(format!(
            "rl-animation-tuning-pending-{}.json",
            std::process::id()
        ));
        let mut tuning = TuningValues::default();
        tuning.set(TuningId::PlayerAnimationEccentricity, 0.6);
        tuning.set(TuningId::PlayerAnimationScale, 2.0);
        tuning.set(TuningId::PlayerAnimationOffsetX, 1.5);
        tuning.set(TuningId::PlayerAnimationFollowSpeed, 12.0);

        write_pending_tuning(&path, &tuning).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "{\n  \"player_animation_eccentricity\": 0.6,\n  \"player_animation_scale\": 2,\n  \"player_animation_offset_x\": 1.5,\n  \"player_animation_follow_speed\": 12\n}\n"
        );
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn writes_only_non_default_values_and_empties_file_at_defaults() {
        let path =
            std::env::temp_dir().join(format!("rl-tuning-pending-{}.json", std::process::id()));
        let mut tuning = TuningValues::default();
        tuning.set(TuningId::PlayerSpeed, 14.0);
        tuning.set(TuningId::CameraViewportWidth, 45.0);

        write_pending_tuning(&path, &tuning).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "{\n  \"player_speed\": 14,\n  \"camera_viewport_width\": 45\n}\n"
        );

        tuning.set(TuningId::PlayerSpeed, crate::tuning::PLAYER_SPEED_DEFAULT);
        tuning.set(
            TuningId::CameraViewportWidth,
            crate::tuning::CAMERA_VIEWPORT_WIDTH_DEFAULT,
        );
        write_pending_tuning(&path, &tuning).expect("writing unchanged tuning should succeed");
        assert_eq!(fs::read_to_string(&path).unwrap(), "");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_non_finite_values() {
        let path =
            std::env::temp_dir().join(format!("rl-tuning-invalid-{}.json", std::process::id()));
        let mut tuning = TuningValues::default();
        tuning.set(TuningId::PlayerSpeed, f32::NAN);

        assert_eq!(
            write_pending_tuning(&path, &tuning).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert!(!path.exists());
    }
}
