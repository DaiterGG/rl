use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use crate::entities::{
    gun::Gun,
    inventory::Inventory,
    player::{MovementInput, Player},
};

use super::debug_ui::DebugUi;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum InputAction {
    ToggleDebugUi,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Attack,
}

impl InputAction {
    const ALL: [Self; 6] = [
        Self::ToggleDebugUi,
        Self::MoveUp,
        Self::MoveDown,
        Self::MoveLeft,
        Self::MoveRight,
        Self::Attack,
    ];
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum InputBinding {
    Key(KeyCode),
    Mouse(MouseButton),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputPhase {
    Pressed,
    Held,
    Released,
    #[default]
    Idle,
}

impl InputPhase {
    pub fn is_down(self) -> bool {
        matches!(self, Self::Pressed | Self::Held)
    }
}

#[derive(Event, Clone, Copy, Debug)]
pub struct InputTransition {
    pub binding: InputBinding,
    pub action: InputAction,
    pub phase: InputPhase,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InputCollectionSet;

#[derive(Resource)]
pub struct InputBindings {
    bindings: HashMap<InputBinding, InputAction>,
}

impl Default for InputBindings {
    fn default() -> Self {
        let bindings = HashMap::from([
            (InputBinding::Key(KeyCode::F6), InputAction::ToggleDebugUi),
            (InputBinding::Key(KeyCode::KeyW), InputAction::MoveUp),
            (InputBinding::Key(KeyCode::ArrowUp), InputAction::MoveUp),
            (InputBinding::Key(KeyCode::KeyS), InputAction::MoveDown),
            (InputBinding::Key(KeyCode::ArrowDown), InputAction::MoveDown),
            (InputBinding::Key(KeyCode::KeyA), InputAction::MoveLeft),
            (InputBinding::Key(KeyCode::ArrowLeft), InputAction::MoveLeft),
            (InputBinding::Key(KeyCode::KeyD), InputAction::MoveRight),
            (
                InputBinding::Key(KeyCode::ArrowRight),
                InputAction::MoveRight,
            ),
            (InputBinding::Mouse(MouseButton::Left), InputAction::Attack),
        ]);

        Self { bindings }
    }
}

impl InputBindings {
    pub fn bind(&mut self, binding: InputBinding, action: InputAction) -> Option<InputAction> {
        self.bindings.insert(binding, action)
    }

    pub fn unbind(&mut self, binding: InputBinding) -> Option<InputAction> {
        self.bindings.remove(&binding)
    }

    pub fn rebind(&mut self, binding: InputBinding, action: InputAction) {
        self.bindings
            .retain(|_, bound_action| *bound_action != action);
        self.bindings.insert(binding, action);
    }
}

#[derive(Clone, Copy)]
struct BindingState {
    action: InputAction,
    phase: InputPhase,
}

#[derive(Resource, Default)]
pub struct InputState {
    bindings: HashMap<InputBinding, BindingState>,
    actions: HashMap<InputAction, InputPhase>,
    pending_transitions: Vec<InputTransition>,
}

impl InputState {
    pub fn binding_phase(&self, binding: InputBinding) -> InputPhase {
        self.bindings
            .get(&binding)
            .map_or(InputPhase::Idle, |state| state.phase)
    }

    pub fn action_phase(&self, action: InputAction) -> InputPhase {
        self.actions
            .get(&action)
            .copied()
            .unwrap_or(InputPhase::Idle)
    }
}

fn transition_phase(was_down: bool, is_down: bool) -> InputPhase {
    match (was_down, is_down) {
        (false, true) => InputPhase::Pressed,
        (true, true) => InputPhase::Held,
        (true, false) => InputPhase::Released,
        (false, false) => InputPhase::Idle,
    }
}

fn binding_is_down(
    binding: InputBinding,
    keyboard: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
) -> bool {
    match binding {
        InputBinding::Key(key) => keyboard.pressed(key),
        InputBinding::Mouse(button) => mouse.pressed(button),
    }
}

pub struct InputEventsPlugin;

impl Plugin for InputEventsPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(handle_input_transition)
            .init_resource::<InputBindings>()
            .init_resource::<InputState>()
            .add_systems(Update, collect_input_state.in_set(InputCollectionSet))
            .add_systems(FixedUpdate, dispatch_input_transitions);
    }
}

fn collect_input_state(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    bindings: Res<InputBindings>,
    mut input_state: ResMut<InputState>,
    mut player_inputs: Query<&mut MovementInput, With<Player>>,
) {
    let previous_bindings = std::mem::take(&mut input_state.bindings);
    let previous_actions = std::mem::take(&mut input_state.actions);
    let mut next_bindings = HashMap::new();
    let mut active_actions = HashSet::new();
    let mut transitions = Vec::new();

    for (binding, action) in &bindings.bindings {
        let previous = previous_bindings.get(binding).copied();
        if let Some(previous) = previous {
            if previous.action != *action && previous.phase.is_down() {
                transitions.push(InputTransition {
                    binding: *binding,
                    action: previous.action,
                    phase: InputPhase::Released,
                });
            }
        }

        let is_down = binding_is_down(*binding, &keyboard, &mouse);
        let was_down =
            previous.is_some_and(|state| state.action == *action && state.phase.is_down());
        let phase = transition_phase(was_down, is_down);

        if is_down {
            active_actions.insert(*action);
        }
        if matches!(phase, InputPhase::Pressed | InputPhase::Released) {
            transitions.push(InputTransition {
                binding: *binding,
                action: *action,
                phase,
            });
        }
        next_bindings.insert(
            *binding,
            BindingState {
                action: *action,
                phase,
            },
        );
    }

    for (binding, previous) in &previous_bindings {
        if !bindings.bindings.contains_key(binding) && previous.phase.is_down() {
            next_bindings.insert(
                *binding,
                BindingState {
                    action: previous.action,
                    phase: InputPhase::Released,
                },
            );
            transitions.push(InputTransition {
                binding: *binding,
                action: previous.action,
                phase: InputPhase::Released,
            });
        }
    }

    let mut next_actions = HashMap::new();
    for action in InputAction::ALL {
        let was_down = previous_actions
            .get(&action)
            .is_some_and(|phase| phase.is_down());
        next_actions.insert(
            action,
            transition_phase(was_down, active_actions.contains(&action)),
        );
    }

    input_state.bindings = next_bindings;
    input_state.actions = next_actions;
    input_state.pending_transitions.extend(transitions);

    let mut direction = Vec2::ZERO;
    if input_state.action_phase(InputAction::MoveUp).is_down() {
        direction.y += 1.0;
    }
    if input_state.action_phase(InputAction::MoveDown).is_down() {
        direction.y -= 1.0;
    }
    if input_state.action_phase(InputAction::MoveLeft).is_down() {
        direction.x -= 1.0;
    }
    if input_state.action_phase(InputAction::MoveRight).is_down() {
        direction.x += 1.0;
    }
    direction = direction.normalize_or_zero();

    for mut player_input in &mut player_inputs {
        player_input.0 = direction;
    }
}

fn dispatch_input_transitions(mut input_state: ResMut<InputState>, mut commands: Commands) {
    for transition in std::mem::take(&mut input_state.pending_transitions) {
        commands.trigger(transition);
    }
}

fn handle_input_transition(
    transition: On<InputTransition>,
    mut debug_ui: ResMut<DebugUi>,
    player_inventories: Query<&Inventory, With<Player>>,
    mut guns: Query<&mut Gun>,
) {
    if transition.phase != InputPhase::Pressed {
        return;
    }

    match transition.action {
        InputAction::ToggleDebugUi => debug_ui.enabled = !debug_ui.enabled,
        InputAction::Attack => {
            for inventory in &player_inventories {
                if let Some(gun_entity) = inventory.slots.iter().flatten().next() {
                    guns.get_mut(*gun_entity)
                        .expect("An occupied inventory slot should reference a Gun")
                        .shoot();
                }
            }
        }
        _ => {}
    }
}
