use bevy::{app::AppExit, prelude::*};

pub(super) fn install(app: &mut App) {
    app.init_resource::<CloseTimer>()
        .add_systems(Startup, start_timer)
        .add_systems(Update, exit_when_timer_finishes);
}

#[derive(Resource)]
struct CloseTimer(Timer);

impl Default for CloseTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(1.0, TimerMode::Once))
    }
}

fn start_timer(mut timer: ResMut<CloseTimer>) {
    timer.0.reset();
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
