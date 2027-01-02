use bevy::{prelude::*, transform::TransformSystems};

use crate::{
    game_state::GameState,
    gun::Gun,
    input_events::{InputCollectionSet, MouseWorldPosition},
    player::Player,
    player_animation::{Hand, MovementIndicator},
    player_inventory::PlayerInventory,
};

use super::screenshots::IntegrationScreenshot;

const TEST_TIMEOUT_SECONDS: f32 = 8.0;

pub(super) fn install(app: &mut App) {
    app.init_resource::<GunFrontLayeringTest>()
        .add_systems(Startup, enter_combat)
        .add_systems(PreUpdate, aim_hand_below_player.after(InputCollectionSet))
        .add_systems(
            PostUpdate,
            inspect_gun_layering.after(TransformSystems::Propagate),
        );
}

#[derive(Resource)]
struct GunFrontLayeringTest {
    timeout: Timer,
    screenshot_requested: bool,
}

impl Default for GunFrontLayeringTest {
    fn default() -> Self {
        Self {
            timeout: Timer::from_seconds(TEST_TIMEOUT_SECONDS, TimerMode::Once),
            screenshot_requested: false,
        }
    }
}

fn enter_combat(mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::GameCombat);
}

fn aim_hand_below_player(
    mut mouse_world_position: ResMut<MouseWorldPosition>,
    mut indicators: Query<&mut MovementIndicator, With<Player>>,
) {
    mouse_world_position.0 = None;
    for mut indicator in &mut indicators {
        indicator.last_direction = Vec2::NEG_Y;
    }
}

fn inspect_gun_layering(
    time: Res<Time<Real>>,
    mut test: ResMut<GunFrontLayeringTest>,
    screenshot_status: Res<super::screenshots::ScreenshotStatus>,
    players: Query<(&GlobalTransform, &PlayerInventory, &Children), With<Player>>,
    guns: Query<(Entity, &GlobalTransform, &Visibility), With<Gun>>,
    hands: Query<&GlobalTransform, With<Hand>>,
    mut screenshot_requests: MessageWriter<IntegrationScreenshot>,
    mut app_exit: MessageWriter<AppExit>,
) {
    test.timeout.tick(time.delta());
    let Some((player_transform, inventory, children)) = players.iter().next() else {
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
    let Ok((_, gun_transform, visibility)) = guns.get(gun_entity) else {
        assert!(
            !test.timeout.is_finished(),
            "Timed out waiting for the selected gun to spawn"
        );
        return;
    };
    let Some(hand_transform) = children.iter().find_map(|child| hands.get(child).ok()) else {
        assert!(
            !test.timeout.is_finished(),
            "Timed out waiting for the Hand to spawn"
        );
        return;
    };

    if !test.screenshot_requested {
        if hand_transform.translation().z <= player_transform.translation().z {
            assert!(
                !test.timeout.is_finished(),
                "Hand did not move in front of the player before timeout"
            );
            return;
        }

        screenshot_requests.write(IntegrationScreenshot);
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

    let player_z = player_transform.translation().z;
    let hand_z = hand_transform.translation().z;
    let gun_z = gun_transform.translation().z;
    let gun_in_front = gun_z > player_z;
    info!(
        "gun-front-layering: player_z={player_z:.3}, hand_z={hand_z:.3}, gun_z={gun_z:.3}, visibility={visibility:?}, gun_in_front={gun_in_front}"
    );
    assert!(
        gun_in_front,
        "Selected gun is not in front of the player: player_z={player_z}, hand_z={hand_z}, gun_z={gun_z}"
    );
    app_exit.write(AppExit::Success);
}
