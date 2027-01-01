use bevy::{camera::ScalingMode, prelude::*};

use crate::{
    player::Player,
    tuning::{TuningId, TuningValues},
};

pub fn spawn_camera(mut commands: Commands, tuning: Res<TuningValues>) {
    commands.spawn((
        Camera2d,
        CameraFollowOffset::default(),
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedHorizontal {
                viewport_width: tuning.get(TuningId::CameraViewportWidth),
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

#[derive(Component, Default)]
pub struct CameraFollowOffset(pub Vec2);

pub fn follow_player(
    players: Query<&Transform, With<Player>>,
    mut cameras: Query<(&mut Transform, &CameraFollowOffset), (With<Camera2d>, Without<Player>)>,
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
    let Some((mut camera_transform, offset)) = cameras.next() else {
        return;
    };

    assert!(
        cameras.next().is_none(),
        "Expected at most one Camera2d component, found multiple"
    );

    camera_transform.translation.x = player_position.translation.x + offset.0.x;
    camera_transform.translation.y = player_position.translation.y + offset.0.y;
}
