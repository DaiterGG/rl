use std::collections::HashMap;

use bevy::prelude::*;

use crate::entities::{player::MovementInput, player::Player};

use super::debug_ui::DebugUi;

#[derive(Event)]
pub struct ToggleDebugUi;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InputAction {
    ToggleDebugUi,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InputCollectionSet;

#[derive(Resource)]
pub struct InputBindings {
    bindings: HashMap<KeyCode, InputAction>,
}

impl Default for InputBindings {
    fn default() -> Self {
        let bindings = HashMap::from([
            (KeyCode::F6, InputAction::ToggleDebugUi),
            (KeyCode::KeyW, InputAction::MoveUp),
            (KeyCode::ArrowUp, InputAction::MoveUp),
            (KeyCode::KeyS, InputAction::MoveDown),
            (KeyCode::ArrowDown, InputAction::MoveDown),
            (KeyCode::KeyA, InputAction::MoveLeft),
            (KeyCode::ArrowLeft, InputAction::MoveLeft),
            (KeyCode::KeyD, InputAction::MoveRight),
            (KeyCode::ArrowRight, InputAction::MoveRight),
        ]);

        Self { bindings }
    }
}

impl InputBindings {
    pub fn bind(&mut self, key: KeyCode, action: InputAction) -> Option<InputAction> {
        self.bindings.insert(key, action)
    }

    pub fn unbind(&mut self, key: KeyCode) -> Option<InputAction> {
        self.bindings.remove(&key)
    }

    pub fn rebind(&mut self, key: KeyCode, action: InputAction) {
        self.bindings
            .retain(|_, bound_action| *bound_action != action);
        self.bindings.insert(key, action);
    }
}

pub struct InputEventsPlugin;

impl Plugin for InputEventsPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(toggle_debug_ui)
            .init_resource::<InputBindings>()
            .add_systems(Update, dispatch_keyboard_events.in_set(InputCollectionSet));
    }
}

fn dispatch_keyboard_events(
    keyboard: Res<ButtonInput<KeyCode>>,
    bindings: Res<InputBindings>,
    mut commands: Commands,
    mut player_inputs: Query<&mut MovementInput, With<Player>>,
) {
    let mut direction = Vec2::ZERO;

    for (key, action) in &bindings.bindings {
        match action {
            InputAction::ToggleDebugUi if keyboard.just_pressed(*key) => {
                commands.trigger(ToggleDebugUi);
            }
            InputAction::MoveUp if keyboard.pressed(*key) => direction.y += 1.0,
            InputAction::MoveDown if keyboard.pressed(*key) => direction.y -= 1.0,
            InputAction::MoveLeft if keyboard.pressed(*key) => direction.x -= 1.0,
            InputAction::MoveRight if keyboard.pressed(*key) => direction.x += 1.0,
            _ => {}
        }
    }

    direction = direction.normalize_or_zero();
    for mut player_input in &mut player_inputs {
        player_input.0 = direction;
    }
}

fn toggle_debug_ui(_: On<ToggleDebugUi>, mut debug_ui: ResMut<DebugUi>) {
    debug_ui.enabled = !debug_ui.enabled;
}
