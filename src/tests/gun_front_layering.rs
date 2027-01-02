use bevy::{
    camera::{RenderTarget, visibility::VisibilitySystems},
    prelude::*,
    render::render_resource::TextureFormat,
    transform::TransformSystems,
};

use crate::{
    game_state::GameState,
    gun::Gun,
    input_events::{InputCollectionSet, MouseWorldPosition},
    player::Player,
    player_animation::Hand,
    player_inventory::PlayerInventory,
};

use super::screenshots::IntegrationScreenshot;

const TEST_TIMEOUT_SECONDS: f32 = 8.0;
const MOUSE_HOLD_SECONDS: f32 = 0.25;
const MOUSE_MOVE_SECONDS: f32 = 0.75;
const RENDER_STABLE_SECONDS: f32 = 1.0;

pub(super) fn install(app: &mut App) {
    app.init_resource::<GunFrontLayeringTest>()
        .init_resource::<LayeringScreenshotImage>()
        .add_systems(Update, setup_render_target)
        .add_systems(Startup, enter_combat)
        .add_systems(PreUpdate, move_mouse_for_test.after(InputCollectionSet))
        .add_systems(
            PostUpdate,
            inspect_gun_layering
                .after(TransformSystems::Propagate)
                .after(VisibilitySystems::CheckVisibility),
        );
}

#[derive(Resource)]
struct GunFrontLayeringTest {
    timeout: Timer,
    render_stable: Timer,
    screenshot_requested: bool,
}

#[derive(Resource, Default)]
struct LayeringScreenshotImage(Option<Handle<Image>>);

fn setup_render_target(
    mut commands: Commands,
    mut screenshot_image: ResMut<LayeringScreenshotImage>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    cameras: Query<(&Projection, &Transform), With<Camera2d>>,
) {
    if screenshot_image.0.is_some() {
        return;
    }

    let window = windows
        .single()
        .expect("Expected a primary window for the layering screenshot");
    let width = window.physical_width();
    let height = window.physical_height();
    if width == 0 || height == 0 {
        return;
    }
    let image = images.add(Image::new_target_texture(
        width,
        height,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    let mut cameras = cameras.iter();
    let Some((projection, transform)) = cameras.next() else {
        panic!("Expected the main camera before configuring the layering screenshot");
    };
    assert!(
        cameras.next().is_none(),
        "Expected exactly one camera for the layering screenshot"
    );
    commands.spawn((
        Name::new("Layering Screenshot Camera"),
        Camera2d,
        projection.clone(),
        transform.clone(),
        RenderTarget::Image(image.clone().into()),
    ));
    screenshot_image.0 = Some(image);
}

impl Default for GunFrontLayeringTest {
    fn default() -> Self {
        Self {
            timeout: Timer::from_seconds(TEST_TIMEOUT_SECONDS, TimerMode::Once),
            render_stable: Timer::from_seconds(RENDER_STABLE_SECONDS, TimerMode::Once),
            screenshot_requested: false,
        }
    }
}

fn enter_combat(mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::GameCombat);
}

fn move_mouse_for_test(
    test: Res<GunFrontLayeringTest>,
    mut mouse_world_position: ResMut<MouseWorldPosition>,
    players: Query<&Transform, With<Player>>,
) {
    let Some(player_transform) = players.iter().next() else {
        mouse_world_position.0 = None;
        return;
    };

    let elapsed = test.timeout.elapsed_secs();
    let movement_progress = ((elapsed - MOUSE_HOLD_SECONDS) / MOUSE_MOVE_SECONDS).clamp(0.0, 1.0);
    let mouse_offset = Vec2::X.lerp(Vec2::NEG_Y, movement_progress);
    mouse_world_position.0 = Some(player_transform.translation.truncate() + mouse_offset);
}

fn inspect_gun_layering(
    time: Res<Time<Real>>,
    mut test: ResMut<GunFrontLayeringTest>,
    screenshot_status: Res<super::screenshots::ScreenshotStatus>,
    players: Query<
        (
            &GlobalTransform,
            &PlayerInventory,
            &Children,
            &ViewVisibility,
        ),
        With<Player>,
    >,
    guns: Query<(Entity, &GlobalTransform, &Visibility, &ViewVisibility), With<Gun>>,
    hands: Query<(&GlobalTransform, &ViewVisibility), With<Hand>>,
    screenshot_image: Res<LayeringScreenshotImage>,
    mut screenshot_requests: MessageWriter<IntegrationScreenshot>,
    mut app_exit: MessageWriter<AppExit>,
) {
    test.timeout.tick(time.delta());
    let Some((player_transform, inventory, children, player_view_visibility)) =
        players.iter().next()
    else {
        assert!(
            !test.timeout.is_finished(),
            "Timed out waiting for the player to spawn"
        );
        return;
    };
    let Some(gun_entity) = inventory
        .active_slots
        .get(inventory.selected_slot)
        .copied()
        .flatten()
    else {
        panic!("Player has no gun in the selected active slot");
    };
    let Ok((_, gun_transform, visibility, gun_view_visibility)) = guns.get(gun_entity) else {
        assert!(
            !test.timeout.is_finished(),
            "Timed out waiting for the selected gun to spawn"
        );
        return;
    };
    let Some((hand_transform, hand_view_visibility)) =
        children.iter().find_map(|child| hands.get(child).ok())
    else {
        assert!(
            !test.timeout.is_finished(),
            "Timed out waiting for the Hand to spawn"
        );
        return;
    };

    let hand_is_in_front = hand_transform.translation().z > player_transform.translation().z;
    let all_visuals_visible =
        player_view_visibility.get() && gun_view_visibility.get() && hand_view_visibility.get();

    let Some(screenshot_image) = screenshot_image.0.as_ref() else {
        assert!(
            !test.timeout.is_finished(),
            "Timed out waiting for the layering screenshot target to become available"
        );
        return;
    };

    if !test.screenshot_requested {
        if !hand_is_in_front || !all_visuals_visible {
            test.render_stable.reset();
            assert!(
                !test.timeout.is_finished(),
                "Timed out waiting for the Hand to move in front with player, gun, and Hand visible"
            );
            return;
        }
        if !test.render_stable.tick(time.delta()).is_finished() {
            return;
        }
        screenshot_requests.write(IntegrationScreenshot(RenderTarget::Image(
            screenshot_image.clone().into(),
        )));
        test.screenshot_requested = true;
        return;
    }

    if !screenshot_status.captured {
        assert!(
            !test.timeout.is_finished(),
            "Timed out waiting for the layering screenshot to be captured"
        );
        return;
    }
    if !screenshot_status.has_player_pixels {
        assert!(
            !test.timeout.is_finished(),
            "Timed out waiting for the player sprite to appear in the layering screenshot"
        );
        screenshot_requests.write(IntegrationScreenshot(RenderTarget::Image(
            screenshot_image.clone().into(),
        )));
        return;
    }

    assert!(
        screenshot_status.has_gun_pixels_over_player,
        "The gun does not appear over the player in the layering screenshot"
    );

    let player_z = player_transform.translation().z;
    let hand_z = hand_transform.translation().z;
    let gun_z = gun_transform.translation().z;
    let gun_in_front = gun_z > player_z;
    info!(
        "gun-front-layering: player_z={player_z:.3}, hand_z={hand_z:.3}, gun_z={gun_z:.3}, visibility={visibility:?}, screenshot_non_black={}, screenshot_player_pixels={}, screenshot_gun_over_player={}, gun_in_front={gun_in_front}",
        screenshot_status.has_non_black_pixels,
        screenshot_status.has_player_pixels,
        screenshot_status.has_gun_pixels_over_player,
    );
    assert!(
        screenshot_status.has_non_black_pixels,
        "The layering screenshot is entirely black"
    );
    assert!(
        gun_in_front,
        "Selected gun is not in front of the player: player_z={player_z}, hand_z={hand_z}, gun_z={gun_z}"
    );
    app_exit.write(AppExit::Success);
}
