use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button},
};

mod entities;
mod systems;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::BLACK))
        .init_resource::<systems::debug_ui::DebugUi>()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "rougelike".into(),
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(systems::input_events::InputEventsPlugin)
        .init_state::<systems::game_state::GameState>()
        .add_observer(on_start_button_activated)
        .add_systems(Startup, (systems::camera::spawn_camera, init_game_world))
        .add_systems(
            OnEnter(systems::game_state::GameState::MainMenu),
            spawn_menu,
        )
        .add_systems(
            OnExit(systems::game_state::GameState::MainMenu),
            despawn_menu,
        )
        .add_systems(
            FixedUpdate,
            (entities::map::update, systems::collision::bullet_hits)
                .run_if(in_state(systems::game_state::GameState::GameCombat)),
        )
        .add_systems(
            Update,
            (
                systems::movement::reset_character_velocity,
                systems::movement::apply_player_input
                    .after(systems::input_events::InputCollectionSet),
                entities::gun::update.after(systems::input_events::InputCollectionSet),
                systems::movement::separate_overlapping_hitboxes,
                systems::movement::integrate_velocity,
                systems::camera::follow_player,
                systems::debug_ui::draw_hitboxes,
            )
                .chain()
                .run_if(in_state(systems::game_state::GameState::GameCombat)),
        )
        .run();
}

fn init_game_world(mut commands: Commands) {
    entities::map::init(&mut commands);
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
                Text::new("Resume"),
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
    start_buttons: Query<(), With<StartButton>>,
    mut next_state: ResMut<NextState<systems::game_state::GameState>>,
) {
    if start_buttons.get(activate.entity).is_err() {
        return;
    }

    next_state.set(systems::game_state::GameState::GameCombat);
}

fn despawn_menu(mut commands: Commands, menus: Query<Entity, With<MenuRoot>>) {
    for menu in &menus {
        commands.entity(menu).despawn();
    }
}
