use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button},
};

mod bullet;
mod bullet_registry;
mod camera;
mod collision;
mod debug;
mod enemy;
mod game_state;
mod gun;
mod gun_registry;
mod health;
mod hitbox;
mod input_events;
mod inventory;
mod map;
mod modifier;
mod movement;
mod player;
mod player_animation;
mod player_inventory;
mod tuning;
mod velocity;

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
mod tests;

fn main() {
    #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
    let int_test_name = match tests::requested_test() {
        Ok(test_name) => test_name,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };

    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_hz(100.0))
        .insert_resource(ClearColor(Color::BLACK))
        .init_resource::<debug::DebugUi>()
        .init_resource::<tuning::TuningValues>()
        .add_plugins(debug::DebugUiPlugin)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "rougelike".into(),
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(input_events::InputEventsPlugin)
        .init_state::<game_state::GameState>()
        .add_observer(on_start_button_activated)
        .add_systems(Startup, (camera::spawn_camera, init_game_world))
        .add_systems(OnEnter(game_state::GameState::MainMenu), spawn_menu)
        .add_systems(OnExit(game_state::GameState::MainMenu), despawn_menu)
        .add_systems(
            FixedUpdate,
            map::update.run_if(in_state(game_state::GameState::GameCombat)),
        )
        .add_systems(
            FixedUpdate,
            (
                movement::reset_character_velocity,
                movement::apply_player_input,
                gun::update,
                collision::resolve_entity_pushes,
                velocity::integrate,
                collision::bullet_hits,
            )
                .chain()
                .run_if(in_state(game_state::GameState::GameCombat)),
        )
        .add_systems(Update, player_animation::spawn_movement_indicator_visuals)
        .add_systems(
            Update,
            (
                camera::follow_player,
                debug::draw_hitboxes,
                player_animation::update_movement_indicator_direction,
                debug::draw_movement_indicator,
            )
                .chain()
                .run_if(in_state(game_state::GameState::GameCombat)),
        );

    #[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
    if let Some(test_name) = int_test_name {
        if let Err(error) = tests::install(&mut app, &test_name) {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }

    app.run();
}

fn init_game_world(mut commands: Commands, tuning: Res<tuning::TuningValues>) {
    map::init(&mut commands, tuning.get(tuning::TuningId::PlayerHealth));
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
    mut next_state: ResMut<NextState<game_state::GameState>>,
) {
    if start_buttons.get(activate.entity).is_err() {
        return;
    }

    next_state.set(game_state::GameState::GameCombat);
}

fn despawn_menu(mut commands: Commands, menus: Query<Entity, With<MenuRoot>>) {
    for menu in &menus {
        commands.entity(menu).despawn();
    }
}
