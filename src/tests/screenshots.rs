use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
};

pub(super) fn install(app: &mut App) -> Result<(), String> {
    let run_dir = run_directory()?;
    std::fs::create_dir_all(&run_dir).map_err(|error| {
        format!(
            "Failed to create screenshot directory '{}': {error}",
            run_dir.display()
        )
    })?;

    app.insert_resource(ScreenshotRunDirectory(run_dir))
        .init_resource::<ScreenshotSequence>()
        .init_resource::<ScreenshotStatus>()
        .add_message::<IntegrationScreenshot>()
        .add_systems(Update, capture_requested_screenshots);

    Ok(())
}

#[derive(Resource)]
struct ScreenshotRunDirectory(PathBuf);

#[derive(Resource, Default)]
struct ScreenshotSequence(u64);

#[derive(Resource, Default)]
pub(super) struct ScreenshotStatus {
    pub(super) captured: bool,
    pub(super) has_non_black_pixels: bool,
    pub(super) has_player_pixels: bool,
    pub(super) has_gun_pixels_over_player: bool,
}

#[derive(Message)]
pub(super) struct IntegrationScreenshot(pub(super) RenderTarget);

fn run_directory() -> Result<PathBuf, String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("Failed to get the integration test run timestamp: {error}"))?
        .as_nanos();

    Ok(PathBuf::from("target")
        .join("integration-tests")
        .join(timestamp.to_string()))
}

fn capture_requested_screenshots(
    mut commands: Commands,
    mut requests: MessageReader<IntegrationScreenshot>,
    run_dir: Res<ScreenshotRunDirectory>,
    mut sequence: ResMut<ScreenshotSequence>,
    mut status: ResMut<ScreenshotStatus>,
) {
    for request in requests.read() {
        status.captured = false;
        status.has_non_black_pixels = false;
        status.has_player_pixels = false;
        status.has_gun_pixels_over_player = false;
        let path = run_dir.0.join(format!("screenshot-{:03}.png", sequence.0));
        sequence.0 += 1;
        info!("Saving integration screenshot to '{}'.", path.display());
        commands
            .spawn(Screenshot(request.0.clone()))
            .observe(save_to_disk(path))
            .observe(mark_screenshot_captured);
    }
}

fn mark_screenshot_captured(
    screenshot: On<ScreenshotCaptured>,
    mut status: ResMut<ScreenshotStatus>,
) {
    status.captured = true;
    match screenshot.image.clone().try_into_dynamic() {
        Ok(image) => {
            let pixels = image.to_rgb8();
            status.has_non_black_pixels = pixels.pixels().any(|pixel| pixel.0 != [0, 0, 0]);
            let player_bounds = pixels
                .enumerate_pixels()
                .filter_map(|(x, y, pixel)| {
                    let [red, green, blue] = pixel.0;
                    (green > 150 && red < 50 && blue < 50).then_some((x, y))
                })
                .fold(None::<(u32, u32, u32, u32)>, |bounds, (x, y)| {
                    Some(match bounds {
                        Some((min_x, min_y, max_x, max_y)) => {
                            (min_x.min(x), min_y.min(y), max_x.max(x), max_y.max(y))
                        }
                        None => (x, y, x, y),
                    })
                });
            status.has_player_pixels = player_bounds.is_some();
            status.has_gun_pixels_over_player =
                player_bounds.is_some_and(|(min_x, min_y, max_x, max_y)| {
                    (min_y..=max_y).any(|y| {
                        (min_x..=max_x).any(|x| {
                            let [red, green, blue] = pixels.get_pixel(x, y).0;
                            red < 100 && green < 100 && blue < 100
                        })
                    })
                });
        }
        Err(error) => error!("Failed to inspect the integration screenshot: {error}"),
    }
}
