use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use bevy::{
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
}

#[derive(Message, Default)]
pub(super) struct IntegrationScreenshot;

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
) {
    for _ in requests.read() {
        let path = run_dir.0.join(format!("screenshot-{:03}.png", sequence.0));
        sequence.0 += 1;
        info!("Saving integration screenshot to '{}'.", path.display());
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path))
            .observe(mark_screenshot_captured);
    }
}

fn mark_screenshot_captured(
    _screenshot: On<ScreenshotCaptured>,
    mut status: ResMut<ScreenshotStatus>,
) {
    status.captured = true;
}
