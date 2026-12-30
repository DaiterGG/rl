use bevy::prelude::*;

use crate::hitbox::Hitbox;

#[derive(Resource, Default)]
pub struct DebugUi {
    pub panel_open: bool,
    pub hitboxes_enabled: bool,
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
