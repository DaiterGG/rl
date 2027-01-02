use bevy::{
    camera::ScalingMode,
    input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel},
    input_focus::InputFocus,
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::{Activate, Button},
};

use crate::{
    camera,
    debug::{DebugScreen, DebugUi},
    player::Player,
    tuning::{TuningId, TuningValues},
};

use super::{
    debug_tab_panel_node, spawn_debug_screen_tabs,
    tuning_controls::{
        FloatTuningDragHandle, drag_value_delta, spawn_float_tuning_control,
        update_float_tuning_inputs,
    },
};

const MIN_CAMERA_SCALE: f32 = 0.2;
const MAX_CAMERA_SCALE: f32 = 5.0;
const WHEEL_ZOOM_SENSITIVITY: f32 = 0.15;

pub struct CameraViewPlugin;

impl Plugin for CameraViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ViewCameraOffset>()
            .add_systems(Startup, spawn_view_panel)
            .add_systems(
                Update,
                (
                    sync_view_panel,
                    sync_animation_editor,
                    update_view_controls,
                    update_float_tuning_inputs,
                    drag_animation_tuning_values,
                ),
            )
            .add_systems(
                Update,
                (zoom_with_mouse_wheel, apply_camera_offset)
                    .chain()
                    .after(camera::follow_player),
            )
            .add_observer(toggle_time_on_activate)
            .add_observer(toggle_cursor_zoom_on_activate)
            .add_observer(zoom_camera_on_activate)
            .add_observer(toggle_animation_editor_on_activate);
    }
}

#[derive(Resource, Default)]
struct ViewCameraOffset(Vec2);

#[derive(Component)]
struct ViewPanel;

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

#[derive(Component)]
struct AnimationEditorToggleButton;

#[derive(Component)]
struct AnimationEditorToggleLabel;

#[derive(Component)]
struct AnimationEditorPanel;

#[derive(Default)]
struct AnimationDragState {
    active: Option<TuningId>,
}

fn spawn_view_panel(mut commands: Commands, tuning: Res<TuningValues>) {
    commands
        .spawn((
            Name::new("View Panel"),
            ViewPanel,
            GlobalZIndex(100),
            debug_tab_panel_node(),
        ))
        .with_children(|panel| {
            panel.spawn((
                Name::new("View Panel Heading"),
                Text::new("View"),
                TextFont::from_font_size(14.0),
                TextColor(Color::WHITE),
            ));
            spawn_debug_screen_tabs(panel);

            panel.spawn((
                Name::new("Time Toggle"),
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
                    Name::new("Time Toggle Label"),
                    Text::new("Time: Running"),
                    TimeToggleLabel,
                    TextFont::from_font_size(11.0),
                    TextColor(Color::WHITE),
                )],
            ));
            panel.spawn((
                Name::new("Cursor Zoom Toggle"),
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
                    Name::new("Cursor Zoom Toggle Label"),
                    Text::new("Wheel Zoom: Off"),
                    CursorZoomToggleLabel,
                    TextFont::from_font_size(11.0),
                    TextColor(Color::WHITE),
                )],
            ));
            panel.spawn((
                Name::new("Animation Editor Toggle"),
                Button,
                Hovered::default(),
                AnimationEditorToggleButton,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(26.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.2, 0.2, 0.24)),
                children![(
                    Name::new("Animation Editor Toggle Label"),
                    Text::new("Edit Player Animation"),
                    AnimationEditorToggleLabel,
                    TextFont::from_font_size(11.0),
                    TextColor(Color::WHITE),
                )],
            ));
            panel
                .spawn((
                    Name::new("Player Animation Editor"),
                    AnimationEditorPanel,
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(3.0),
                        display: Display::None,
                        ..default()
                    },
                ))
                .with_children(|editor| {
                    editor.spawn((
                        Name::new("Player Animation Editor Heading"),
                        Text::new("Player Animation"),
                        TextFont::from_font_size(12.0),
                        TextColor(Color::srgb(0.85, 0.88, 0.94)),
                    ));
                    spawn_float_tuning_control(
                        editor,
                        TuningId::PlayerAnimationEccentricity,
                        "Eccentricity",
                        "player_animation_eccentricity",
                        false,
                        tuning.get(TuningId::PlayerAnimationEccentricity),
                        0,
                    );
                    spawn_float_tuning_control(
                        editor,
                        TuningId::PlayerAnimationScale,
                        "Scale",
                        "player_animation_scale",
                        false,
                        tuning.get(TuningId::PlayerAnimationScale),
                        1,
                    );
                    spawn_float_tuning_control(
                        editor,
                        TuningId::PlayerAnimationOffsetX,
                        "Offset X",
                        "player_animation_offset_x",
                        false,
                        tuning.get(TuningId::PlayerAnimationOffsetX),
                        2,
                    );
                    spawn_float_tuning_control(
                        editor,
                        TuningId::PlayerAnimationOffsetY,
                        "Offset Y",
                        "player_animation_offset_y",
                        false,
                        tuning.get(TuningId::PlayerAnimationOffsetY),
                        3,
                    );
                    spawn_float_tuning_control(
                        editor,
                        TuningId::PlayerAnimationFollowSpeed,
                        "Follow Speed",
                        "player_animation_follow_speed",
                        false,
                        tuning.get(TuningId::PlayerAnimationFollowSpeed),
                        4,
                    );
                });
            panel
                .spawn((
                    Name::new("Camera Zoom Controls"),
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(4.0),
                        ..default()
                    },
                ))
                .with_children(|zoom_buttons| {
                    zoom_buttons.spawn((
                        Name::new("Camera Zoom Out"),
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
                            Name::new("Camera Zoom Out Label"),
                            Text::new("Zoom -"),
                            TextFont::from_font_size(11.0),
                            TextColor(Color::WHITE),
                        )],
                    ));
                    zoom_buttons.spawn((
                        Name::new("Camera Zoom In"),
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
                            Name::new("Camera Zoom In Label"),
                            Text::new("Zoom +"),
                            TextFont::from_font_size(11.0),
                            TextColor(Color::WHITE),
                        )],
                    ));
                });
        });
}

fn sync_view_panel(debug_ui: Res<DebugUi>, mut panels: Query<&mut Node, With<ViewPanel>>) {
    let display = if debug_ui.panel_open && debug_ui.screen == DebugScreen::View {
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

fn sync_animation_editor(
    debug_ui: Res<DebugUi>,
    mut editors: Query<&mut Node, With<AnimationEditorPanel>>,
    mut labels: Query<&mut Text, With<AnimationEditorToggleLabel>>,
) {
    let editing = debug_ui.player_animation_edit_enabled;
    for mut node in &mut editors {
        node.display = if editing {
            Display::Flex
        } else {
            Display::None
        };
    }

    for mut label in &mut labels {
        let text = if editing {
            "Editing Player Animation (click to close)"
        } else {
            "Edit Player Animation"
        };
        if label.0 != text {
            label.0 = text.to_owned();
        }
    }
}

fn update_view_controls(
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
        adjust_camera_zoom(&mut projection, zoom_amount);
    }
}

fn toggle_animation_editor_on_activate(
    activate: On<Activate>,
    buttons: Query<(), With<AnimationEditorToggleButton>>,
    mut debug_ui: ResMut<DebugUi>,
    mut input_focus: ResMut<InputFocus>,
) {
    if buttons.get(activate.entity).is_ok() {
        debug_ui.player_animation_edit_enabled = !debug_ui.player_animation_edit_enabled;
        input_focus.clear();
    }
}

fn drag_animation_tuning_values(
    debug_ui: Res<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    windows: Query<&Window>,
    fields: Query<(&Hovered, Has<Pressed>, &FloatTuningDragHandle)>,
    mut input_focus: ResMut<InputFocus>,
    mut drag: Local<AnimationDragState>,
    mut tuning: ResMut<TuningValues>,
) {
    let motion_delta = mouse_motion
        .read()
        .fold(Vec2::ZERO, |delta, motion| delta + motion.delta);
    let Some(window) = windows.iter().next() else {
        drag.active = None;
        return;
    };

    if !debug_ui.panel_open
        || debug_ui.screen != DebugScreen::View
        || !debug_ui.player_animation_edit_enabled
    {
        drag.active = None;
        return;
    }

    if mouse.just_pressed(MouseButton::Left) {
        drag.active = fields
            .iter()
            .find(|(hovered, pressed, _)| hovered.get() || *pressed)
            .map(|(_, _, field)| field.0);
        if drag.active.is_some() {
            input_focus.clear();
        }
    }

    if mouse.pressed(MouseButton::Left)
        && !mouse.just_pressed(MouseButton::Left)
        && let Some(id) = drag.active
    {
        let delta_x = motion_delta.x / window.scale_factor();
        if delta_x != 0.0 {
            let shift_pressed =
                keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
            let control_pressed =
                keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
            let value = tuning.get(id) + drag_value_delta(delta_x, shift_pressed, control_pressed);
            tuning.set(id, value);
        }
    }

    if mouse.just_released(MouseButton::Left) {
        drag.active = None;
    }
}

fn zoom_with_mouse_wheel(
    debug_ui: Res<DebugUi>,
    mut wheel_events: MessageReader<MouseWheel>,
    windows: Query<&Window>,
    mut camera_offsets: ResMut<ViewCameraOffset>,
    mut cameras: Query<&mut Projection, With<Camera2d>>,
) {
    if !debug_ui.panel_open || debug_ui.screen != DebugScreen::View || !debug_ui.cursor_zoom_enabled
    {
        wheel_events.clear();
        return;
    }

    for event in wheel_events.read() {
        let Ok(window) = windows.get(event.window) else {
            continue;
        };
        let Some(cursor) = window.cursor_position() else {
            continue;
        };
        let window_size = Vec2::new(window.width(), window.height());
        if window_size.min_element() <= 0.0 {
            continue;
        }

        let Ok(mut projection) = cameras.single_mut() else {
            continue;
        };
        let Projection::Orthographic(orthographic) = &mut *projection else {
            continue;
        };
        let Some(base_view_size) = base_view_size(orthographic, window_size) else {
            continue;
        };

        let scroll = match event.unit {
            MouseScrollUnit::Line => event.y,
            MouseScrollUnit::Pixel => event.y / 100.0,
        };
        let old_scale = orthographic.scale;
        let new_scale = zoom_scale(old_scale, scroll);
        if new_scale == old_scale {
            continue;
        }

        let cursor_fraction = Vec2::new(cursor.x / window_size.x, 1.0 - cursor.y / window_size.y);
        let translation_delta = cursor_zoom_translation_delta(
            cursor_fraction,
            base_view_size,
            orthographic.viewport_origin,
            old_scale,
            new_scale,
        );

        orthographic.scale = new_scale;
        camera_offsets.0 += translation_delta;
    }
}

fn apply_camera_offset(
    camera_offset: Res<ViewCameraOffset>,
    players: Query<&Transform, With<Player>>,
    mut cameras: Query<&mut Transform, (With<Camera2d>, Without<Player>)>,
) {
    if camera_offset.0 == Vec2::ZERO {
        return;
    }

    let Some(player_transform) = players.iter().next() else {
        return;
    };
    let Some(mut camera_transform) = cameras.iter_mut().next() else {
        return;
    };

    camera_transform.translation.x = player_transform.translation.x + camera_offset.0.x;
    camera_transform.translation.y = player_transform.translation.y + camera_offset.0.y;
}

pub(super) fn adjust_camera_zoom(projection: &mut Projection, amount: f32) {
    if let Projection::Orthographic(orthographic) = projection {
        orthographic.scale = zoom_scale(orthographic.scale, amount);
    }
}

fn cursor_zoom_translation_delta(
    cursor_fraction: Vec2,
    base_view_size: Vec2,
    viewport_origin: Vec2,
    old_scale: f32,
    new_scale: f32,
) -> Vec2 {
    (cursor_fraction - viewport_origin) * base_view_size * (old_scale - new_scale)
}

fn base_view_size(orthographic: &OrthographicProjection, window_size: Vec2) -> Option<Vec2> {
    if window_size.min_element() <= 0.0 {
        return None;
    }

    match orthographic.scaling_mode {
        ScalingMode::FixedHorizontal { viewport_width } => Some(Vec2::new(
            viewport_width,
            viewport_width * window_size.y / window_size.x,
        )),
        _ => None,
    }
}

fn zoom_scale(scale: f32, amount: f32) -> f32 {
    (scale * (-amount * WHEEL_ZOOM_SENSITIVITY).exp()).clamp(MIN_CAMERA_SCALE, MAX_CAMERA_SCALE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_zoom_offset_keeps_world_point_under_cursor_stationary() {
        let cursor_fraction = Vec2::new(0.75, 0.25);
        let origin = Vec2::splat(0.5);
        let base_view_size = Vec2::new(20.0, 10.0);
        let old_scale = 1.0;
        let new_scale = 0.5;

        let translation_delta = cursor_zoom_translation_delta(
            cursor_fraction,
            base_view_size,
            origin,
            old_scale,
            new_scale,
        );
        let old_cursor_world = (cursor_fraction - origin) * base_view_size * old_scale;
        let new_cursor_world =
            translation_delta + (cursor_fraction - origin) * base_view_size * new_scale;

        assert_eq!(old_cursor_world, new_cursor_world);
        assert_eq!(translation_delta, Vec2::new(2.5, -1.25));
    }

    #[test]
    fn zoom_scale_clamps_to_supported_limits() {
        assert_eq!(zoom_scale(MIN_CAMERA_SCALE, 100.0), MIN_CAMERA_SCALE);
        assert_eq!(zoom_scale(MAX_CAMERA_SCALE, -100.0), MAX_CAMERA_SCALE);
    }
}
