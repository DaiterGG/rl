use std::collections::{HashMap, HashSet};

use bevy::{input::InputSystems, prelude::*};

use crate::{debug::DebugUi, map::Map};

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum InputAction {
    ToggleDebugUi,
    ToggleTimeStop,
    OpenPauseMenu,
    ToggleGameplayOverlay,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Attack,
}

impl InputAction {
    const ALL: [Self; 9] = [
        Self::ToggleDebugUi,
        Self::ToggleTimeStop,
        Self::OpenPauseMenu,
        Self::ToggleGameplayOverlay,
        Self::MoveUp,
        Self::MoveDown,
        Self::MoveLeft,
        Self::MoveRight,
        Self::Attack,
    ];

    fn is_ui_only(self) -> bool {
        matches!(
            self,
            Self::ToggleDebugUi
                | Self::ToggleTimeStop
                | Self::OpenPauseMenu
                | Self::ToggleGameplayOverlay
        )
    }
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
    pub fn is_pressed(self) -> bool {
        matches!(self, Self::Pressed | Self::Held)
    }
}

/// Describes one change between raw input states for a single binding/action pair.
///
/// Observe this event for edge-triggered behavior. For behavior that depends on an
/// action remaining down, poll [`InputState`] instead.
#[derive(Event, Clone, Copy, Debug)]
pub struct InputTransition {
    /// The physical key or mouse button that changed.
    pub binding: InputBinding,
    /// The logical action assigned to the binding.
    pub action: InputAction,
    /// The input state at the point of the transition.
    pub phase: InputPhase,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InputCollectionSet;

#[derive(Resource, Default)]
pub struct MouseWorldPosition(pub Option<Vec2>);

#[derive(Resource)]
pub struct InputBindings {
    bindings: HashMap<InputBinding, InputAction>,
}

impl Default for InputBindings {
    fn default() -> Self {
        let bindings = HashMap::from([
            (InputBinding::Key(KeyCode::F2), InputAction::ToggleDebugUi),
            (InputBinding::Key(KeyCode::F3), InputAction::ToggleTimeStop),
            (
                InputBinding::Key(KeyCode::Tab),
                InputAction::ToggleGameplayOverlay,
            ),
            (
                InputBinding::Key(KeyCode::Escape),
                InputAction::OpenPauseMenu,
            ),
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

/// Current logical input phases. Poll this resource for continuous gameplay behavior.
/// Gameplay edges are queued for `FixedUpdate`; UI-only edges are dispatched in `Update`.
#[derive(Resource, Default)]
pub struct InputState {
    bindings: HashMap<InputBinding, BindingState>,
    actions: HashMap<InputAction, InputPhase>,
    pending_gameplay_transitions: Vec<InputTransition>,
    pending_ui_transitions: Vec<InputTransition>,
}

impl InputState {
    pub fn binding_phase(&self, binding: InputBinding) -> InputPhase {
        self.bindings
            .get(&binding)
            .map_or(InputPhase::Idle, |state| state.phase)
    }

    /// Returns an action's current phase, including its initial press and release edges.
    pub fn action_phase(&self, action: InputAction) -> InputPhase {
        self.actions
            .get(&action)
            .copied()
            .unwrap_or(InputPhase::Idle)
    }

    pub fn binding_is_pressed(&self, binding: InputBinding) -> bool {
        self.binding_phase(binding).is_pressed()
    }

    /// Returns true while the action is pressed or held.
    ///
    /// Use this for continuous behavior; compare [`Self::action_phase`] with
    /// [`InputPhase::Pressed`] to respond only once when the action begins.
    pub fn is_pressed(&self, action: InputAction) -> bool {
        self.action_phase(action).is_pressed()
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
            .init_resource::<MouseWorldPosition>()
            .add_systems(
                PreUpdate,
                collect_input_state
                    .in_set(InputCollectionSet)
                    .after(InputSystems),
            )
            .add_systems(Update, dispatch_ui_input_transitions)
            .add_systems(FixedUpdate, dispatch_gameplay_input_transitions);
    }
}

fn collect_input_state(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    bindings: Res<InputBindings>,
    mut input_state: ResMut<InputState>,
    mut mouse_world_position: ResMut<MouseWorldPosition>,
    maps: Query<(), With<Map>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
) {
    mouse_world_position.0 = None;
    if !maps.is_empty() {
        if let (Some(window), Some((camera, camera_transform))) =
            (windows.iter().next(), cameras.iter().next())
        {
            mouse_world_position.0 = window.cursor_position().and_then(|cursor_position| {
                camera
                    .viewport_to_world_2d(camera_transform, cursor_position)
                    .ok()
            });
        }
    }

    let previous_bindings = std::mem::take(&mut input_state.bindings);
    let previous_actions = std::mem::take(&mut input_state.actions);
    let mut next_bindings = HashMap::new();
    let mut active_actions = HashSet::new();
    let mut transitions = Vec::new();

    for (binding, action) in &bindings.bindings {
        let previous = previous_bindings.get(binding).copied();
        if let Some(previous) = previous {
            if previous.action != *action && previous.phase.is_pressed() {
                transitions.push(InputTransition {
                    binding: *binding,
                    action: previous.action,
                    phase: InputPhase::Released,
                });
            }
        }

        let is_down = binding_is_down(*binding, &keyboard, &mouse);
        let was_down =
            previous.is_some_and(|state| state.action == *action && state.phase.is_pressed());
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
        if !bindings.bindings.contains_key(binding) && previous.phase.is_pressed() {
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
            .is_some_and(|phase| phase.is_pressed());
        next_actions.insert(
            action,
            transition_phase(was_down, active_actions.contains(&action)),
        );
    }

    input_state.bindings = next_bindings;
    input_state.actions = next_actions;
    for transition in transitions {
        if transition.action.is_ui_only() {
            input_state.pending_ui_transitions.push(transition);
        } else {
            input_state.pending_gameplay_transitions.push(transition);
        }
    }
}

fn dispatch_gameplay_input_transitions(
    mut input_state: ResMut<InputState>,
    mut commands: Commands,
) {
    for transition in std::mem::take(&mut input_state.pending_gameplay_transitions) {
        commands.trigger(transition);
    }
}

fn dispatch_ui_input_transitions(mut input_state: ResMut<InputState>, mut commands: Commands) {
    for transition in std::mem::take(&mut input_state.pending_ui_transitions) {
        commands.trigger(transition);
    }
}

fn handle_input_transition(
    transition: On<InputTransition>,
    mut debug_ui: ResMut<DebugUi>,
    mut time: ResMut<Time<Virtual>>,
) {
    if transition.phase != InputPhase::Pressed {
        return;
    }

    match transition.action {
        InputAction::ToggleDebugUi => debug_ui.panel_open = !debug_ui.panel_open,
        InputAction::ToggleTimeStop if debug_ui.panel_open => time.toggle(),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct ObservedTransitions(Vec<InputAction>);

    fn record_transition(
        transition: On<InputTransition>,
        mut observed: ResMut<ObservedTransitions>,
    ) {
        observed.0.push(transition.action);
    }

    #[test]
    fn ui_edges_dispatch_in_update_and_gameplay_edges_wait_for_fixed_update() {
        let mut app = App::new();
        app.init_resource::<InputState>()
            .init_resource::<DebugUi>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<ObservedTransitions>()
            .add_observer(handle_input_transition)
            .add_observer(record_transition)
            .add_systems(Update, dispatch_ui_input_transitions)
            .add_systems(FixedUpdate, dispatch_gameplay_input_transitions);

        {
            let mut input_state = app.world_mut().resource_mut::<InputState>();
            input_state.pending_ui_transitions.push(InputTransition {
                binding: InputBinding::Key(KeyCode::F2),
                action: InputAction::ToggleDebugUi,
                phase: InputPhase::Pressed,
            });
            input_state
                .pending_gameplay_transitions
                .push(InputTransition {
                    binding: InputBinding::Mouse(MouseButton::Left),
                    action: InputAction::Attack,
                    phase: InputPhase::Pressed,
                });
        }

        app.world_mut().run_schedule(Update);
        assert!(app.world().resource::<DebugUi>().panel_open);
        assert_eq!(
            app.world().resource::<ObservedTransitions>().0,
            [InputAction::ToggleDebugUi]
        );

        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(
            app.world().resource::<ObservedTransitions>().0,
            [InputAction::ToggleDebugUi, InputAction::Attack]
        );
    }

    #[test]
    fn input_collected_in_pre_update_is_available_to_the_next_fixed_tick() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<DebugUi>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<ObservedTransitions>()
            .add_plugins(InputEventsPlugin)
            .add_observer(record_transition);

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        app.world_mut().run_schedule(PreUpdate);

        assert_eq!(
            app.world()
                .resource::<InputState>()
                .action_phase(InputAction::MoveRight),
            InputPhase::Pressed
        );

        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(
            app.world().resource::<ObservedTransitions>().0,
            [InputAction::MoveRight]
        );
    }

    #[test]
    fn escape_is_bound_to_the_ui_pause_action() {
        let bindings = InputBindings::default();

        assert_eq!(
            bindings.bindings.get(&InputBinding::Key(KeyCode::Escape)),
            Some(&InputAction::OpenPauseMenu)
        );
        assert!(InputAction::OpenPauseMenu.is_ui_only());
    }

    #[test]
    fn tab_is_bound_to_the_gameplay_overlay_action() {
        let bindings = InputBindings::default();

        assert_eq!(
            bindings.bindings.get(&InputBinding::Key(KeyCode::Tab)),
            Some(&InputAction::ToggleGameplayOverlay)
        );
        assert!(InputAction::ToggleGameplayOverlay.is_ui_only());
    }

    #[test]
    fn f3_toggles_time_only_while_debug_ui_is_open() {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<DebugUi>()
            .add_plugins(InputEventsPlugin);
        app.world_mut().resource_mut::<DebugUi>().panel_open = true;

        {
            let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keyboard.press(KeyCode::F3);
        }
        app.world_mut().run_schedule(PreUpdate);
        app.world_mut().run_schedule(Update);
        assert!(app.world().resource::<Time<Virtual>>().is_paused());

        {
            let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keyboard.release(KeyCode::F3);
        }
        app.world_mut().run_schedule(PreUpdate);
        app.world_mut().run_schedule(Update);

        {
            let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keyboard.press(KeyCode::F3);
        }
        app.world_mut().run_schedule(PreUpdate);
        app.world_mut().run_schedule(Update);
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());

        app.world_mut().resource_mut::<DebugUi>().panel_open = false;
        {
            let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keyboard.release(KeyCode::F3);
        }
        app.world_mut().run_schedule(PreUpdate);
        app.world_mut().run_schedule(Update);

        {
            let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keyboard.press(KeyCode::F3);
        }
        app.world_mut().run_schedule(PreUpdate);
        app.world_mut().run_schedule(Update);
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
    }
}
