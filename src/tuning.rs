use bevy::prelude::*;

#[cfg(not(target_arch = "wasm32"))]
use std::{fs, io, path::Path};

pub const PLAYER_SPEED_DEFAULT: f32 = 10.0;
pub const PLAYER_HEALTH_DEFAULT: f32 = 1.0;
pub const CAMERA_VIEWPORT_WIDTH_DEFAULT: f32 = 30.0;
pub const PLAYER_ANIMATION_ECCENTRICITY_DEFAULT: f32 = 0.97;
pub const PLAYER_ANIMATION_SCALE_DEFAULT: f32 = 0.46;
pub const PLAYER_ANIMATION_OFFSET_X_DEFAULT: f32 = 0.0;
pub const PLAYER_ANIMATION_OFFSET_Y_DEFAULT: f32 = -0.28;
pub const PLAYER_ANIMATION_FOLLOW_SPEED_DEFAULT: f32 = 8.0;
pub const PENDING_TUNING_FILE: &str = "tuning-pending.json";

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

    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_pending_file(&self) -> io::Result<()> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(PENDING_TUNING_FILE);
        self.write_pending_file(&path)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn write_pending_file(&self, path: &Path) -> io::Result<()> {
        let defaults = Self::default();
        if !self.player_speed.is_finite()
            || !self.player_health.is_finite()
            || !self.camera_viewport_width.is_finite()
            || !self.player_animation_eccentricity.is_finite()
            || !self.player_animation_scale.is_finite()
            || !self.player_animation_offset_x.is_finite()
            || !self.player_animation_offset_y.is_finite()
            || !self.player_animation_follow_speed.is_finite()
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "tuning values must be finite numbers",
            ));
        }

        let mut entries = Vec::new();
        if self.player_speed != defaults.player_speed {
            entries.push(format!("  \"player_speed\": {}", self.player_speed));
        }
        if self.player_health != defaults.player_health {
            entries.push(format!("  \"player_health\": {}", self.player_health));
        }
        if self.camera_viewport_width != defaults.camera_viewport_width {
            entries.push(format!(
                "  \"camera_viewport_width\": {}",
                self.camera_viewport_width
            ));
        }
        if self.player_animation_eccentricity != defaults.player_animation_eccentricity {
            entries.push(format!(
                "  \"player_animation_eccentricity\": {}",
                self.player_animation_eccentricity
            ));
        }
        if self.player_animation_scale != defaults.player_animation_scale {
            entries.push(format!(
                "  \"player_animation_scale\": {}",
                self.player_animation_scale
            ));
        }
        if self.player_animation_offset_x != defaults.player_animation_offset_x {
            entries.push(format!(
                "  \"player_animation_offset_x\": {}",
                self.player_animation_offset_x
            ));
        }
        if self.player_animation_offset_y != defaults.player_animation_offset_y {
            entries.push(format!(
                "  \"player_animation_offset_y\": {}",
                self.player_animation_offset_y
            ));
        }
        if self.player_animation_follow_speed != defaults.player_animation_follow_speed {
            entries.push(format!(
                "  \"player_animation_follow_speed\": {}",
                self.player_animation_follow_speed
            ));
        }

        let contents = if entries.is_empty() {
            String::new()
        } else {
            format!("{{\n{}\n}}\n", entries.join(",\n"))
        };
        fs::write(path, contents)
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

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn saves_animation_values_to_the_pending_tuning_file() {
        let path = std::env::temp_dir().join(format!(
            "rl-animation-tuning-pending-{}.json",
            std::process::id()
        ));
        let mut tuning = TuningValues::default();
        tuning.set(TuningId::PlayerAnimationEccentricity, 0.6);
        tuning.set(TuningId::PlayerAnimationScale, 2.0);
        tuning.set(TuningId::PlayerAnimationOffsetX, 1.5);
        tuning.set(TuningId::PlayerAnimationFollowSpeed, 12.0);

        tuning.write_pending_file(&path).unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "{\n  \"player_animation_eccentricity\": 0.6,\n  \"player_animation_scale\": 2,\n  \"player_animation_offset_x\": 1.5,\n  \"player_animation_follow_speed\": 12\n}\n"
        );
        std::fs::remove_file(path).unwrap();
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn writes_only_non_default_values_and_empties_file_at_defaults() {
        let path =
            std::env::temp_dir().join(format!("rl-tuning-pending-{}.json", std::process::id()));
        let mut tuning = TuningValues::default();
        tuning.set(TuningId::PlayerSpeed, 14.0);
        tuning.set(TuningId::CameraViewportWidth, 45.0);

        tuning.write_pending_file(&path).unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "{\n  \"player_speed\": 14,\n  \"camera_viewport_width\": 45\n}\n"
        );

        tuning.set(TuningId::PlayerSpeed, PLAYER_SPEED_DEFAULT);
        tuning.set(TuningId::CameraViewportWidth, CAMERA_VIEWPORT_WIDTH_DEFAULT);
        tuning
            .write_pending_file(&path)
            .expect("writing unchanged tuning should succeed");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
        std::fs::remove_file(path).unwrap();
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn rejects_non_finite_values() {
        let path =
            std::env::temp_dir().join(format!("rl-tuning-invalid-{}.json", std::process::id()));
        let mut tuning = TuningValues::default();
        tuning.set(TuningId::PlayerSpeed, f32::NAN);

        assert_eq!(
            tuning.write_pending_file(&path).unwrap_err().kind(),
            std::io::ErrorKind::InvalidInput
        );
        assert!(!path.exists());
    }
}
