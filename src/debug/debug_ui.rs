use bevy::prelude::*;

use crate::hitbox::Hitbox;

#[derive(Resource)]
pub struct DebugUi {
    pub panel_open: bool,
    pub screen: DebugScreen,
    pub hitboxes_enabled: bool,
    pub player_wall_collision_enabled: bool,
    pub cursor_zoom_enabled: bool,
    pub player_animation_edit_enabled: bool,
}

#[derive(Clone, Copy, Component, Debug, Default, PartialEq, Eq)]
pub enum DebugScreen {
    #[default]
    Original,
    View,
}

#[derive(Component)]
pub struct DebugScreenButton(pub DebugScreen);

impl Default for DebugUi {
    fn default() -> Self {
        Self {
            panel_open: false,
            screen: DebugScreen::Original,
            hitboxes_enabled: false,
            player_wall_collision_enabled: true,
            cursor_zoom_enabled: false,
            player_animation_edit_enabled: false,
        }
    }
}

pub fn draw_hitboxes(
    debug_ui: Res<DebugUi>,
    hitboxes: Query<(&Transform, &Hitbox)>,
    mut gizmos: Gizmos,
) {
    if !debug_ui.hitboxes_enabled {
        return;
    }

    for (transform, hitbox) in &hitboxes {
        let center = transform.translation.truncate() + hitbox.offset;
        gizmos.rect_2d(
            Isometry2d::from_translation(center),
            hitbox.size(),
            Color::srgb(0.1, 1.0, 0.1),
        );
    }
}
