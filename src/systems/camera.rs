use bevy::{camera::ScalingMode, prelude::*};

use crate::entities::player::Player;

const VIEWPORT_WIDTH: f32 = 30.0;

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedHorizontal {
                viewport_width: VIEWPORT_WIDTH,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

pub fn follow_player(
    players: Query<&Transform, With<Player>>,
    mut cameras: Query<&mut Transform, (With<Camera2d>, Without<Player>)>,
) {
    let mut players = players.iter();
    let Some(player_position) = players.next() else {
        return;
    };

    assert!(
        players.next().is_none(),
        "Expected at most one Player component, found multiple"
    );

    let mut cameras = cameras.iter_mut();
    let Some(mut camera_transform) = cameras.next() else {
        return;
    };

    assert!(
        cameras.next().is_none(),
        "Expected at most one Camera2d component, found multiple"
    );

    camera_transform.translation.x = player_position.translation.x;
    camera_transform.translation.y = player_position.translation.y;
}
