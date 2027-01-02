use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{Activate, Button},
};

mod controls_ui;
mod debug_ui;
mod inspector_ui;
mod player_animation_debug;
mod tuning_controls;
mod tuning_ui;
mod view_ui;

pub use debug_ui::{DebugScreen, DebugScreenButton, DebugUi, draw_hitboxes};
pub use inspector_ui::WorldInspectorUiPlugin;
pub use player_animation_debug::draw_movement_indicator;

pub struct DebugUiPlugin;

impl bevy::app::Plugin for DebugUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            tuning_ui::TuningUiPlugin,
            controls_ui::ControlsUiPlugin,
            view_ui::CameraViewPlugin,
        ))
        .add_systems(Update, update_debug_screen_buttons)
        .add_observer(switch_debug_screen_on_activate);
    }
}

fn spawn_debug_screen_tabs(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn((
            Name::new("Debug Tabs"),
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(24.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(3.0),
                ..default()
            },
        ))
        .with_children(|tabs| {
            for (screen, label) in [
                (DebugScreen::Original, "Debug"),
                (DebugScreen::View, "View"),
            ] {
                tabs.spawn((
                    Name::new(format!("{label} Tab")),
                    Button,
                    Hovered::default(),
                    DebugScreenButton(screen),
                    Node {
                        flex_grow: 1.0,
                        height: Val::Px(24.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.2, 0.24)),
                    children![(
                        Name::new(format!("{label} Tab Label")),
                        Text::new(label),
                        TextFont::from_font_size(9.0),
                        TextColor(Color::WHITE),
                    )],
                ));
            }
        });
}

fn debug_tab_panel_node() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(6.0),
        top: Val::Px(6.0),
        width: Val::Px(300.0),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(3.0),
        display: Display::None,
        ..default()
    }
}

fn update_debug_screen_buttons(
    debug_ui: Res<DebugUi>,
    mut buttons: Query<(&DebugScreenButton, &mut BackgroundColor)>,
) {
    for (button, mut background) in &mut buttons {
        let color = if button.0 == debug_ui.screen {
            Color::srgb(0.16, 0.42, 0.22)
        } else {
            Color::srgb(0.2, 0.2, 0.24)
        };
        if background.0 != color {
            background.0 = color;
        }
    }
}

fn switch_debug_screen_on_activate(
    activate: On<Activate>,
    buttons: Query<&DebugScreenButton>,
    mut debug_ui: ResMut<DebugUi>,
) {
    if let Ok(button) = buttons.get(activate.entity) {
        debug_ui.screen = button.0;
    }
}

#[cfg(test)]
mod tests {
    use bevy::{
        input::mouse::{MouseMotion, MouseWheel},
        input_focus::InputFocus,
        prelude::*,
    };

    use crate::{debug::DebugUi, tuning::TuningValues};

    #[cfg(not(target_arch = "wasm32"))]
    use super::tuning_controls::SaveTuningButton;
    use super::{
        DebugScreenButton, DebugUiPlugin,
        tuning_controls::{FloatTuningDragHandle, FloatTuningInput},
    };

    #[test]
    fn debug_tabs_startup_with_shared_navigation() {
        let mut app = App::new();
        app.init_resource::<DebugUi>()
            .init_resource::<TuningValues>()
            .init_resource::<InputFocus>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<Time>()
            .add_message::<MouseMotion>()
            .add_message::<MouseWheel>()
            .add_plugins(DebugUiPlugin);

        app.update();

        let mut tabs = app.world_mut().query::<&DebugScreenButton>();
        assert_eq!(tabs.iter(app.world()).count(), 4);

        let mut inputs = app.world_mut().query::<&FloatTuningInput>();
        assert_eq!(inputs.iter(app.world()).count(), 7);
        let mut drag_handles = app.world_mut().query::<&FloatTuningDragHandle>();
        assert_eq!(drag_handles.iter(app.world()).count(), 7);
        #[cfg(not(target_arch = "wasm32"))]
        let mut save_buttons = app.world_mut().query::<&SaveTuningButton>();
        #[cfg(not(target_arch = "wasm32"))]
        assert_eq!(save_buttons.iter(app.world()).count(), 7);
    }
}
