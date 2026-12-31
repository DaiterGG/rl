use macroquad::prelude::*;

const TILE_SIZE: f32 = 10.0;
const MIN_GRID_SIZE: usize = 5;
const MAX_GRID_SIZE: usize = 10;
const TILE_COLORS: [Color; 5] = [
    Color::new(0.35, 0.78, 0.67, 1.0),
    Color::new(0.95, 0.58, 0.35, 1.0),
    Color::new(0.62, 0.57, 0.9, 1.0),
    Color::new(0.94, 0.78, 0.36, 1.0),
    Color::new(0.91, 0.48, 0.58, 1.0),
];

#[macroquad::main("Tile Viewer")]
async fn main() {
    let (mut columns, mut rows, mut tiles) = generate_grid(None);

    loop {
        clear_background(Color::new(0.08, 0.09, 0.12, 1.0));

        if is_key_pressed(KeyCode::Space) {
            (columns, rows, tiles) = generate_grid(Some((columns, rows)));
        }

        let cell_size = TILE_SIZE;
        let grid_left = (screen_width() - columns as f32 * cell_size) * 0.5;
        let grid_top = (screen_height() - rows as f32 * cell_size) * 0.5;
        for row in 0..rows {
            for column in 0..columns {
                let index = row * columns + column;
                draw_rectangle(
                    grid_left + column as f32 * cell_size + 0.5,
                    grid_top + row as f32 * cell_size + 0.5,
                    cell_size - 1.0,
                    cell_size - 1.0,
                    tiles[index],
                );
            }
        }

        next_frame().await;
    }
}

fn generate_grid(previous: Option<(usize, usize)>) -> (usize, usize, Vec<Color>) {
    loop {
        let columns = macroquad::rand::gen_range(MIN_GRID_SIZE, MAX_GRID_SIZE + 1);
        let rows = macroquad::rand::gen_range(MIN_GRID_SIZE, MAX_GRID_SIZE + 1);
        if previous.is_none_or(|(old_columns, old_rows)| columns != old_columns || rows != old_rows)
        {
            let tiles = (0..columns * rows)
                .map(|_| {
                    let index = macroquad::rand::gen_range(0, TILE_COLORS.len());
                    TILE_COLORS[index]
                })
                .collect();
            return (columns, rows, tiles);
        }
    }
}
