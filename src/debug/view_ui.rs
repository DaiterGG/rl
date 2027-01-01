use bevy::{
    camera::ScalingMode,
    input::mouse::{MouseScrollUnit, MouseWheel},
    prelude::*,
};

use crate::{
    camera,
    debug::{DebugScreen, DebugUi},
    player::Player,
};

const MIN_CAMERA_SCALE: f32 = 0.2;
const MAX_CAMERA_SCALE: f32 = 5.0;
const WHEEL_ZOOM_SENSITIVITY: f32 = 0.15;

pub struct CameraViewPlugin;

impl Plugin for CameraViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ViewCameraOffset>().add_systems(
            Update,
            (zoom_with_mouse_wheel, apply_camera_offset)
                .chain()
                .after(camera::follow_player),
        );
    }
}

#[derive(Resource, Default)]
struct ViewCameraOffset(Vec2);

fn zoom_with_mouse_wheel(
    debug_ui: Res<DebugUi>,
    mut wheel_events: MessageReader<MouseWheel>,
    windows: Query<&Window>,
    mut camera_offsets: ResMut<ViewCameraOffset>,
    mut cameras: Query<&mut Projection, With<Camera2d>>,
) {
    if !debug_ui.panel_open
        || debug_ui.screen != DebugScreen::Controls
        || !debug_ui.cursor_zoom_enabled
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
