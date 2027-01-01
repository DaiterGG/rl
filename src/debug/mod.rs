use bevy::{picking::hover::Hovered, prelude::*, ui_widgets::Button};

mod debug_ui;
mod tuning_ui;
mod view_ui;

pub use debug_ui::{DebugScreen, DebugScreenButton, DebugUi, draw_hitboxes};
pub use tuning_ui::TuningUiPlugin;

fn spawn_debug_screen_tabs(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Px(24.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(3.0),
            ..default()
        })
        .with_children(|tabs| {
            for (screen, label) in [
                (DebugScreen::Tuning, "Tune"),
                (DebugScreen::Controls, "Debug"),
                (DebugScreen::View, "View"),
            ] {
                tabs.spawn((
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
                        Text::new(label),
                        TextFont::from_font_size(9.0),
                        TextColor(Color::WHITE),
                    )],
                ));
            }
        });
}
