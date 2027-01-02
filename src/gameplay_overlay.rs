use bevy::prelude::*;

use crate::{
    game_state::GameState,
    input_events::{InputAction, InputPhase, InputTransition},
};

#[derive(Resource, Default)]
struct GameplayOverlayState {
    expanded: bool,
}

#[derive(Component)]
struct ExpandedOverlayBox;

pub struct GameplayOverlayPlugin;

impl Plugin for GameplayOverlayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameplayOverlayState>()
            .add_systems(OnEnter(GameState::GameCombat), spawn_gameplay_overlay)
            .add_observer(toggle_expansion);
    }
}

fn spawn_gameplay_overlay(mut commands: Commands, mut overlay_state: ResMut<GameplayOverlayState>) {
    overlay_state.expanded = false;
    commands
        .spawn((
            Name::new("Gameplay Overlay"),
            DespawnOnExit(GameState::GameCombat),
            GlobalZIndex(100),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(12.0),
                top: Val::Px(12.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|overlay| {
            for index in 0..4 {
                let mut node = Node {
                    width: Val::Px(80.0),
                    height: Val::Px(40.0),
                    ..default()
                };
                if index >= 2 {
                    node.display = Display::None;
                    overlay.spawn((
                        Name::new(format!("Expanded Gameplay Box {}", index - 1)),
                        ExpandedOverlayBox,
                        node,
                        BackgroundColor(Color::BLACK),
                    ));
                } else {
                    overlay.spawn((
                        Name::new(format!("Gameplay Box {}", index + 1)),
                        node,
                        BackgroundColor(Color::BLACK),
                    ));
                }
            }
        });
}

fn toggle_expansion(
    transition: On<InputTransition>,
    current_state: Res<State<GameState>>,
    mut overlay_state: ResMut<GameplayOverlayState>,
    mut expanded_boxes: Query<&mut Node, With<ExpandedOverlayBox>>,
) {
    if transition.action != InputAction::ToggleGameplayOverlay
        || transition.phase != InputPhase::Pressed
        || *current_state.get() != GameState::GameCombat
    {
        return;
    }

    overlay_state.expanded = !overlay_state.expanded;
    let display = if overlay_state.expanded {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut expanded_boxes {
        node.display = display;
    }
}

#[cfg(test)]
mod tests {
    use bevy::state::app::StatesPlugin;

    use super::*;
    use crate::input_events::InputBinding;

    fn visible_box_count(app: &mut App) -> usize {
        let mut boxes = app.world_mut().query::<&Node>();
        boxes
            .iter(app.world())
            .filter(|node| node.width == Val::Px(80.0) && node.display != Display::None)
            .count()
    }

    #[test]
    fn tab_expands_and_collapses_the_gameplay_overlay() {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .init_state::<GameState>()
            .add_plugins(GameplayOverlayPlugin);
        app.update();

        assert_eq!(visible_box_count(&mut app), 2);

        app.world_mut().trigger(InputTransition {
            binding: InputBinding::Key(KeyCode::Tab),
            action: InputAction::ToggleGameplayOverlay,
            phase: InputPhase::Pressed,
        });
        app.update();
        assert_eq!(visible_box_count(&mut app), 4);

        app.world_mut().trigger(InputTransition {
            binding: InputBinding::Key(KeyCode::Tab),
            action: InputAction::ToggleGameplayOverlay,
            phase: InputPhase::Pressed,
        });
        app.update();
        assert_eq!(visible_box_count(&mut app), 2);

        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::MainMenu);
        app.update();
        assert_eq!(visible_box_count(&mut app), 0);

        app.world_mut().trigger(InputTransition {
            binding: InputBinding::Key(KeyCode::Tab),
            action: InputAction::ToggleGameplayOverlay,
            phase: InputPhase::Pressed,
        });
        assert_eq!(visible_box_count(&mut app), 0);
    }
}
