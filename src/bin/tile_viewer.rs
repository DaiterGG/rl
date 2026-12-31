use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{Activate, Button},
};

const TILE_SIZE: f32 = 10.0;
const MIN_GRID_SIZE: usize = 5;
const MAX_GRID_SIZE: usize = 10;
const MIN_ZOOM: f32 = 0.5;
const MAX_ZOOM: f32 = 4.0;

const TILE_COLORS: [Color; 5] = [
    Color::srgb(0.35, 0.78, 0.67),
    Color::srgb(0.95, 0.58, 0.35),
    Color::srgb(0.62, 0.57, 0.9),
    Color::srgb(0.94, 0.78, 0.36),
    Color::srgb(0.91, 0.48, 0.58),
];

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.08, 0.09, 0.12)))
        .init_resource::<GridState>()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Tile Viewer".into(),
                resolution: (800, 600).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(
            Startup,
            (spawn_camera, spawn_controls, generate_initial_grid),
        )
        .add_systems(Update, (regenerate_grid, apply_zoom, update_grid_status))
        .add_observer(handle_control_activation)
        .run();
}

#[derive(Component)]
struct GridCell;

#[derive(Component)]
struct GridStatus;

#[derive(Component)]
struct GridControl(ControlAction);

#[derive(Clone, Copy)]
enum ControlAction {
    Reset,
    ZoomIn,
    ZoomOut,
}

#[derive(Resource)]
struct GridState {
    columns: usize,
    rows: usize,
    zoom: f32,
    reset_requested: bool,
    zoom_changed: bool,
}

impl Default for GridState {
    fn default() -> Self {
        Self {
            columns: 0,
            rows: 0,
            zoom: 1.0,
            reset_requested: false,
            zoom_changed: false,
        }
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn spawn_controls(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                width: Val::Percent(100.0),
                height: Val::Px(44.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|bar| {
            bar.spawn((
                Text::new("Grid: -- x --"),
                GridStatus,
                TextFont::from_font_size(16.0),
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::right(Val::Px(8.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ));

            spawn_control_button(bar, "Reset", ControlAction::Reset);
            spawn_control_button(bar, "Zoom -", ControlAction::ZoomOut);
            spawn_control_button(bar, "Zoom +", ControlAction::ZoomIn);
        });
}

fn spawn_control_button(
    parent: &mut ChildSpawnerCommands,
    label: &'static str,
    action: ControlAction,
) {
    parent.spawn((
        Button,
        Hovered::default(),
        GridControl(action),
        Node {
            width: Val::Px(76.0),
            height: Val::Px(34.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.18, 0.21, 0.28)),
        children![(
            Text::new(label),
            TextFont::from_font_size(14.0),
            TextColor(Color::WHITE)
        )],
    ));
}

fn generate_initial_grid(mut commands: Commands, mut state: ResMut<GridState>) {
    state.columns = random_grid_size();
    state.rows = random_grid_size();
    spawn_grid_cells(&mut commands, state.columns, state.rows, state.zoom);
}

fn regenerate_grid(
    mut commands: Commands,
    mut state: ResMut<GridState>,
    cells: Query<Entity, With<GridCell>>,
) {
    if !state.reset_requested {
        return;
    }

    state.reset_requested = false;
    let (columns, rows) = random_grid_dimensions(state.columns, state.rows);
    state.columns = columns;
    state.rows = rows;

    for cell in &cells {
        commands.entity(cell).despawn();
    }

    spawn_grid_cells(&mut commands, state.columns, state.rows, state.zoom);
}

fn spawn_grid_cells(commands: &mut Commands, columns: usize, rows: usize, zoom: f32) {
    let width = columns as f32 * TILE_SIZE;
    let height = rows as f32 * TILE_SIZE;
    let left = -width * 0.5 + TILE_SIZE * 0.5;
    let bottom = -height * 0.5 + TILE_SIZE * 0.5;

    for row in 0..rows {
        for column in 0..columns {
            let color_index = rand::random_range(0..TILE_COLORS.len());
            commands.spawn((
                GridCell,
                Sprite::from_color(TILE_COLORS[color_index], Vec2::splat(TILE_SIZE - 1.0)),
                Transform {
                    translation: Vec3::new(
                        left + column as f32 * TILE_SIZE,
                        bottom + row as f32 * TILE_SIZE,
                        0.0,
                    ),
                    scale: Vec3::splat(zoom),
                    ..default()
                },
            ));
        }
    }
}

fn apply_zoom(mut state: ResMut<GridState>, mut cells: Query<&mut Transform, With<GridCell>>) {
    if !state.zoom_changed {
        return;
    }

    state.zoom_changed = false;
    for mut transform in &mut cells {
        transform.scale = Vec3::splat(state.zoom);
    }
}

fn update_grid_status(state: Res<GridState>, mut labels: Query<&mut Text, With<GridStatus>>) {
    if !state.is_changed() {
        return;
    }

    let status = format!(
        "Grid: {} x {}   Zoom: {:.1}x",
        state.columns, state.rows, state.zoom
    );
    for mut label in &mut labels {
        if label.0 != status {
            label.0.clone_from(&status);
        }
    }
}

fn handle_control_activation(
    activate: On<Activate>,
    controls: Query<&GridControl>,
    mut state: ResMut<GridState>,
) {
    let Ok(control) = controls.get(activate.entity) else {
        return;
    };

    match control.0 {
        ControlAction::Reset => state.reset_requested = true,
        ControlAction::ZoomIn => {
            state.zoom = (state.zoom * 1.25).min(MAX_ZOOM);
            state.zoom_changed = true;
        }
        ControlAction::ZoomOut => {
            state.zoom = (state.zoom / 1.25).max(MIN_ZOOM);
            state.zoom_changed = true;
        }
    }
}

fn random_grid_size() -> usize {
    rand::random_range(MIN_GRID_SIZE..=MAX_GRID_SIZE)
}

fn random_grid_dimensions(previous_columns: usize, previous_rows: usize) -> (usize, usize) {
    loop {
        let columns = random_grid_size();
        let rows = random_grid_size();
        if columns != previous_columns || rows != previous_rows {
            return (columns, rows);
        }
    }
}
