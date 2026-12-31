use std::time::Duration;

use bevy::{prelude::*, time::TimeUpdateStrategy};

/// Configures manual time so repeated `app.update()` calls advance without waiting for real time.
pub(super) fn set_simulation_unthrottled(app: &mut App) -> Result<(), String> {
    let timestep = app
        .world()
        .get_resource::<Time<Fixed>>()
        .ok_or_else(|| "Install Bevy's TimePlugin before configuring simulation time.".to_owned())?
        .timestep();
    if app.world().get_resource::<Time<Virtual>>().is_none() {
        return Err("Install Bevy's TimePlugin before configuring simulation time.".to_owned());
    }

    app.insert_resource(TimeUpdateStrategy::ManualDuration(timestep));
    Ok(())
}

/// Makes each app update advance the given amount of simulated time, without pacing rendering.
pub(super) fn set_simulated_fps(app: &mut App, fps: u32) -> Result<(), String> {
    if fps == 0 {
        return Err("Simulated FPS must be greater than zero.".to_owned());
    }
    if app.world().get_resource::<Time<Fixed>>().is_none() {
        return Err("Install Bevy's TimePlugin before configuring simulation time.".to_owned());
    }

    let simulated_frame_duration = Duration::from_secs_f64(1.0 / f64::from(fps));
    {
        let Some(mut virtual_time) = app.world_mut().get_resource_mut::<Time<Virtual>>() else {
            return Err("Install Bevy's TimePlugin before configuring simulation time.".to_owned());
        };
        if virtual_time.max_delta() < simulated_frame_duration {
            virtual_time.set_max_delta(simulated_frame_duration);
        }
    }
    app.insert_resource(TimeUpdateStrategy::ManualDuration(simulated_frame_duration));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct FixedTickCount(usize);

    fn count_fixed_ticks(mut count: ResMut<FixedTickCount>) {
        count.0 += 1;
    }

    fn app_with_fixed_rate() -> App {
        let mut app = App::new();
        app.add_plugins(bevy::time::TimePlugin)
            .insert_resource(Time::<Fixed>::from_hz(100.0))
            .init_resource::<FixedTickCount>()
            .add_systems(FixedUpdate, count_fixed_ticks);
        app
    }

    #[test]
    fn unthrottled_simulation_advances_one_fixed_tick_per_app_update() {
        let mut app = app_with_fixed_rate();

        set_simulation_unthrottled(&mut app).unwrap();
        app.update();
        for _ in 0..4 {
            app.update();
        }

        assert_eq!(app.world().resource::<FixedTickCount>().0, 4);
    }

    #[test]
    fn simulated_fps_advances_fixed_simulation_without_pacing_the_app() {
        let mut app = app_with_fixed_rate();
        set_simulated_fps(&mut app, 10).unwrap();

        app.update();
        app.update();

        assert_eq!(app.world().resource::<FixedTickCount>().0, 10);
    }

    #[test]
    fn simulated_fps_rejects_zero() {
        let mut app = app_with_fixed_rate();

        assert!(set_simulated_fps(&mut app, 0).is_err());
    }
}
