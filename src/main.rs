use bevy::prelude::*;

mod bullet;
mod bullet_registry;
mod camera;
mod collision;
mod debug;
mod enemy;
mod game_state;
mod gameplay_overlay;
mod gun;
mod gun_registry;
mod health;
mod hitbox;
mod input_events;
mod inventory;
mod main_menu;
mod map;
mod menu;
mod modifier;
mod movement;
mod pause_menu;
mod player;
mod player_animation;
mod player_inventory;
mod tuning;
mod velocity;

#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
mod tests;

#[cfg(target_arch = "wasm32")]
const ASSET_ROOT: &str = "res";
#[cfg(not(target_arch = "wasm32"))]
const ASSET_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/res");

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
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: ASSET_ROOT.into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "rougelike".into(),
                        canvas: Some("#bevy".into()),
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((
            debug::DebugUiPlugin,
            debug::WorldInspectorUiPlugin,
            gameplay_overlay::GameplayOverlayPlugin,
        ))
        .add_plugins(input_events::InputEventsPlugin)
        .init_state::<game_state::GameState>()
        .add_sub_state::<game_state::CombatState>()
        .add_sub_state::<game_state::PauseCombatState>()
        .add_observer(pause_menu::on_resume_button_activated)
        .add_observer(main_menu::on_start_button_activated)
        .add_observer(pause_menu::on_main_menu_button_activated)
        .add_observer(pause_menu::toggle_pause_menu_on_input)
        .add_systems(Startup, camera::spawn_camera)
        .add_systems(
            OnEnter(game_state::GameState::MainMenu),
            main_menu::spawn_main_menu,
        )
        .add_systems(
            OnEnter(game_state::PauseCombatState::PauseCombat),
            pause_menu::spawn_pause_menu,
        )
        .add_systems(OnEnter(game_state::GameState::GameCombat), init_game_world)
        .add_systems(
            FixedUpdate,
            map::update
                .run_if(in_state(game_state::CombatState::Combat))
                .run_if(in_state(game_state::PauseCombatState::LiveCombat)),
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
                .run_if(in_state(game_state::CombatState::Combat))
                .run_if(in_state(game_state::PauseCombatState::LiveCombat)),
        )
        .add_systems(
            Update,
            (
                gun::spawn_visuals,
                player_animation::spawn_movement_indicator_visuals,
            )
                .chain()
                .run_if(in_state(game_state::CombatState::Combat))
                .run_if(in_state(game_state::PauseCombatState::LiveCombat)),
        )
        .add_systems(
            Update,
            (
                camera::follow_player,
                debug::draw_hitboxes,
                player_animation::update_hand_direction,
                gun::update_visuals,
                debug::draw_movement_indicator,
            )
                .chain()
                .run_if(in_state(game_state::CombatState::Combat))
                .run_if(in_state(game_state::PauseCombatState::LiveCombat)),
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
