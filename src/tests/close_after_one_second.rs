use bevy::{app::AppExit, prelude::*};

pub(super) fn install(app: &mut App) {
    app.init_resource::<CloseTimer>()
        .add_systems(Startup, (start_timer, request_initial_screenshot))
        .add_systems(Update, exit_when_timer_finishes);
}

#[derive(Resource)]
struct CloseTimer(Timer);

impl Default for CloseTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(5.0, TimerMode::Once))
    }
}

fn start_timer(mut timer: ResMut<CloseTimer>) {
    timer.0.reset();
}

fn request_initial_screenshot(
    mut request: MessageWriter<super::screenshots::IntegrationScreenshot>,
) {
    request.write(super::screenshots::IntegrationScreenshot(
        bevy::render::view::screenshot::Screenshot::primary_window().0,
    ));
}

fn exit_when_timer_finishes(
    time: Res<Time<Real>>,
    mut timer: ResMut<CloseTimer>,
    mut app_exit: MessageWriter<AppExit>,
) {
    if timer.0.tick(time.delta()).just_finished() {
        app_exit.write(AppExit::Success);
    }
}
