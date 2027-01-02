use bevy::{prelude::*, ui_widgets::Button};

pub fn spawn_menu_root(commands: &mut Commands, name: &'static str) -> Entity {
    commands
        .spawn((
            Name::new(name),
            GlobalZIndex(200),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .id()
}

pub fn spawn_menu_button<T: Component>(
    parent: &mut ChildSpawnerCommands<'_>,
    marker: T,
    label: &'static str,
) {
    parent.spawn((
        Name::new(label),
        Button,
        marker,
        Node {
            width: Val::Px(180.0),
            height: Val::Px(60.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.15, 0.25, 0.4)),
        children![(
            Name::new(format!("{label} Label")),
            Text::new(label),
            TextFont::from_font_size(24.0),
            TextColor(Color::WHITE)
        )],
    ));
}
