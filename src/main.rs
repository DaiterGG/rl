use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button},
};

mod entities;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::BLACK))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "rougelike".into(),
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_observer(on_start_button_activated)
        .add_systems(Startup, (spawn_camera, spawn_menu))
        .add_systems(
            FixedUpdate,
            entities::map::update.run_if(entities::map::has_pending_enemies),
        )
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn spawn_menu(mut commands: Commands) {
    commands.spawn((
        Name::new("menu"),
        MenuRoot,
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![(
            Button,
            StartButton,
            Node {
                width: Val::Px(180.0),
                height: Val::Px(60.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.15, 0.25, 0.4)),
            children![(
                Text::new("Start"),
                TextFont::from_font_size(24.0),
                TextColor(Color::WHITE)
            )]
        )],
    ));
}

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct StartButton;

fn on_start_button_activated(
    activate: On<Activate>,
    mut commands: Commands,
    start_buttons: Query<(), With<StartButton>>,
    menus: Query<Entity, With<MenuRoot>>,
) {
    if start_buttons.get(activate.entity).is_err() {
        return;
    }

    for menu in &menus {
        commands.entity(menu).despawn();
    }

    load_first_level(&mut commands);
}

fn load_first_level(commands: &mut Commands) {
    entities::map::init(commands);
    entities::player::init(commands);
}
