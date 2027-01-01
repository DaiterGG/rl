use bevy::prelude::*;

pub const PLAYER_SPEED_DEFAULT: f32 = 10.0;
pub const PLAYER_HEALTH_DEFAULT: f32 = 1.0;
pub const CAMERA_VIEWPORT_WIDTH_DEFAULT: f32 = 30.0;
pub const PLAYER_ANIMATION_ECCENTRICITY_DEFAULT: f32 = 0.97;
pub const PLAYER_ANIMATION_SCALE_DEFAULT: f32 = 0.46;
pub const PLAYER_ANIMATION_OFFSET_X_DEFAULT: f32 = 0.0;
pub const PLAYER_ANIMATION_OFFSET_Y_DEFAULT: f32 = -0.28;
pub const PLAYER_ANIMATION_FOLLOW_SPEED_DEFAULT: f32 = 8.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TuningId {
    PlayerSpeed,
    PlayerHealth,
    CameraViewportWidth,
    PlayerAnimationEccentricity,
    PlayerAnimationScale,
    PlayerAnimationOffsetX,
    PlayerAnimationOffsetY,
    PlayerAnimationFollowSpeed,
}

#[derive(Resource)]
pub struct TuningValues {
    player_speed: f32,
    player_health: f32,
    camera_viewport_width: f32,
    player_animation_eccentricity: f32,
    player_animation_scale: f32,
    player_animation_offset_x: f32,
    player_animation_offset_y: f32,
    player_animation_follow_speed: f32,
}

impl Default for TuningValues {
    fn default() -> Self {
        Self {
            player_speed: PLAYER_SPEED_DEFAULT,
            player_health: PLAYER_HEALTH_DEFAULT,
            camera_viewport_width: CAMERA_VIEWPORT_WIDTH_DEFAULT,
            player_animation_eccentricity: PLAYER_ANIMATION_ECCENTRICITY_DEFAULT,
            player_animation_scale: PLAYER_ANIMATION_SCALE_DEFAULT,
            player_animation_offset_x: PLAYER_ANIMATION_OFFSET_X_DEFAULT,
            player_animation_offset_y: PLAYER_ANIMATION_OFFSET_Y_DEFAULT,
            player_animation_follow_speed: PLAYER_ANIMATION_FOLLOW_SPEED_DEFAULT,
        }
    }
}

impl TuningValues {
    pub fn get(&self, id: TuningId) -> f32 {
        match id {
            TuningId::PlayerSpeed => self.player_speed,
            TuningId::PlayerHealth => self.player_health,
            TuningId::CameraViewportWidth => self.camera_viewport_width,
            TuningId::PlayerAnimationEccentricity => self.player_animation_eccentricity,
            TuningId::PlayerAnimationScale => self.player_animation_scale,
            TuningId::PlayerAnimationOffsetX => self.player_animation_offset_x,
            TuningId::PlayerAnimationOffsetY => self.player_animation_offset_y,
            TuningId::PlayerAnimationFollowSpeed => self.player_animation_follow_speed,
        }
    }

    pub fn set(&mut self, id: TuningId, value: f32) {
        // Clamp only values that require bounds to prevent Rust panics; never clamp any other tuning values.
        match id {
            TuningId::PlayerSpeed => self.player_speed = value,
            TuningId::PlayerHealth => self.player_health = value,
            TuningId::CameraViewportWidth => self.camera_viewport_width = value,
            TuningId::PlayerAnimationEccentricity => {
                self.player_animation_eccentricity = value.clamp(0.0, 0.99)
            }
            TuningId::PlayerAnimationScale => self.player_animation_scale = value.clamp(0.1, 5.0),
            TuningId::PlayerAnimationOffsetX => self.player_animation_offset_x = value,
            TuningId::PlayerAnimationOffsetY => self.player_animation_offset_y = value,
            TuningId::PlayerAnimationFollowSpeed => {
                self.player_animation_follow_speed = value.clamp(0.0, 100.0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_current_gameplay_values() {
        let tuning = TuningValues::default();

        assert_eq!(tuning.get(TuningId::PlayerSpeed), PLAYER_SPEED_DEFAULT);
        assert_eq!(tuning.get(TuningId::PlayerHealth), PLAYER_HEALTH_DEFAULT);
        assert_eq!(
            tuning.get(TuningId::CameraViewportWidth),
            CAMERA_VIEWPORT_WIDTH_DEFAULT
        );
        assert_eq!(
            tuning.get(TuningId::PlayerAnimationEccentricity),
            PLAYER_ANIMATION_ECCENTRICITY_DEFAULT
        );
        assert_eq!(
            tuning.get(TuningId::PlayerAnimationScale),
            PLAYER_ANIMATION_SCALE_DEFAULT
        );
        assert_eq!(
            tuning.get(TuningId::PlayerAnimationOffsetX),
            PLAYER_ANIMATION_OFFSET_X_DEFAULT
        );
        assert_eq!(
            tuning.get(TuningId::PlayerAnimationOffsetY),
            PLAYER_ANIMATION_OFFSET_Y_DEFAULT
        );
        assert_eq!(
            tuning.get(TuningId::PlayerAnimationFollowSpeed),
            PLAYER_ANIMATION_FOLLOW_SPEED_DEFAULT
        );
    }

    #[test]
    fn values_can_be_updated_by_id() {
        let mut tuning = TuningValues::default();
        tuning.set(TuningId::PlayerSpeed, 14.0);

        assert_eq!(tuning.get(TuningId::PlayerSpeed), 14.0);
        assert_eq!(tuning.get(TuningId::PlayerHealth), PLAYER_HEALTH_DEFAULT);
        assert_eq!(
            tuning.get(TuningId::CameraViewportWidth),
            CAMERA_VIEWPORT_WIDTH_DEFAULT
        );
        assert_eq!(
            tuning.get(TuningId::PlayerAnimationScale),
            PLAYER_ANIMATION_SCALE_DEFAULT
        );
    }

    #[test]
    fn animation_tuning_values_are_bounded_where_required() {
        let mut tuning = TuningValues::default();
        tuning.set(TuningId::PlayerAnimationEccentricity, 2.0);
        tuning.set(TuningId::PlayerAnimationScale, 0.0);
        tuning.set(TuningId::PlayerAnimationFollowSpeed, -1.0);

        assert_eq!(tuning.get(TuningId::PlayerAnimationEccentricity), 0.99);
        assert_eq!(tuning.get(TuningId::PlayerAnimationScale), 0.1);
        assert_eq!(tuning.get(TuningId::PlayerAnimationFollowSpeed), 0.0);
    }
}
