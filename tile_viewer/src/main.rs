use macroquad::prelude::*;

const TILE_SIZE: f32 = 10.0;
const MIN_GRID_SIZE: usize = 10;
const MAX_GRID_SIZE: usize = 50;
const MIN_ZOOM: f32 = 0.25;
const MAX_ZOOM: f32 = 8.0;
const BLOB_RADIUS: f32 = 0.72;
const BORDER_NOISE: f32 = 0.03;
const TILE_COLORS: [Color; 5] = [
    Color::new(0.35, 0.78, 0.67, 1.0),
    Color::new(0.95, 0.58, 0.35, 1.0),
    Color::new(0.62, 0.57, 0.9, 1.0),
    Color::new(0.94, 0.78, 0.36, 1.0),
    Color::new(0.91, 0.48, 0.58, 1.0),
];

#[macroquad::main("Tile Viewer")]
async fn main() {
    let (mut columns, mut rows, mut cells, mut tile_color) = generate_grid(None);
    let mut zoom = 1.0_f32;

    loop {
        clear_background(Color::new(0.08, 0.09, 0.12, 1.0));

        if is_key_pressed(KeyCode::Space) {
            (columns, rows, cells, tile_color) = generate_grid(Some((columns, rows)));
        }

        let (_, wheel_y) = mouse_wheel();
        if wheel_y != 0.0 {
            zoom = (zoom * 1.1_f32.powf(wheel_y)).clamp(MIN_ZOOM, MAX_ZOOM);
        }

        let cell_size = TILE_SIZE * zoom;
        let grid_left = (screen_width() - columns as f32 * cell_size) * 0.5;
        let grid_top = (screen_height() - rows as f32 * cell_size) * 0.5;
        for row in 0..rows {
            for column in 0..columns {
                if !cells[row * columns + column] {
                    continue;
                }

                draw_rectangle(
                    grid_left + column as f32 * cell_size + 0.5,
                    grid_top + row as f32 * cell_size + 0.5,
                    cell_size - 1.0,
                    cell_size - 1.0,
                    tile_color,
                );
            }
        }

        next_frame().await;
    }
}

fn generate_grid(previous: Option<(usize, usize)>) -> (usize, usize, Vec<bool>, Color) {
    loop {
        let columns = macroquad::rand::gen_range(MIN_GRID_SIZE, MAX_GRID_SIZE + 1);
        let rows = macroquad::rand::gen_range(MIN_GRID_SIZE, MAX_GRID_SIZE + 1);
        if previous.is_none_or(|(old_columns, old_rows)| columns != old_columns || rows != old_rows)
        {
            let cells = generate_blob_cells(columns, rows);
            let color_index = macroquad::rand::gen_range(0, TILE_COLORS.len());
            return (columns, rows, cells, TILE_COLORS[color_index]);
        }
    }
}

fn generate_blob_cells(columns: usize, rows: usize) -> Vec<bool> {
    let center_x = (columns as f32 - 1.0) * 0.5;
    let center_y = (rows as f32 - 1.0) * 0.5;
    let radius_x = columns as f32 * 0.5;
    let radius_y = rows as f32 * 0.5;

    (0..rows)
        .flat_map(|row| {
            (0..columns).map(move |column| {
                let x = (column as f32 - center_x) / radius_x;
                let y = (row as f32 - center_y) / radius_y;
                let distance = (x * x + y * y).sqrt();
                let noisy_radius =
                    BLOB_RADIUS + macroquad::rand::gen_range(-BORDER_NOISE, BORDER_NOISE);
                distance <= noisy_radius
            })
        })
        .collect()
}
