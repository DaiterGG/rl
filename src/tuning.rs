use bevy::prelude::*;

pub const PLAYER_SPEED_DEFAULT: f32 = 10.0;
pub const PLAYER_HEALTH_DEFAULT: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TuningId {
    PlayerSpeed,
    PlayerHealth,
}

#[derive(Resource)]
pub struct TuningValues {
    player_speed: f32,
    player_health: f32,
}

impl Default for TuningValues {
    fn default() -> Self {
        Self {
            player_speed: PLAYER_SPEED_DEFAULT,
            player_health: PLAYER_HEALTH_DEFAULT,
        }
    }
}

impl TuningValues {
    pub fn get(&self, id: TuningId) -> f32 {
        match id {
            TuningId::PlayerSpeed => self.player_speed,
            TuningId::PlayerHealth => self.player_health,
        }
    }

    pub fn set(&mut self, id: TuningId, value: f32) {
        match id {
            TuningId::PlayerSpeed => self.player_speed = value,
            TuningId::PlayerHealth => self.player_health = value,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_current_gameplay_values() {
        let tuning = TuningValues::default();

        assert_eq!(tuning.get(TuningId::PlayerSpeed), 10.0);
        assert_eq!(tuning.get(TuningId::PlayerHealth), 1.0);
    }

    #[test]
    fn values_can_be_updated_by_id() {
        let mut tuning = TuningValues::default();
        tuning.set(TuningId::PlayerSpeed, 14.0);

        assert_eq!(tuning.get(TuningId::PlayerSpeed), 14.0);
        assert_eq!(tuning.get(TuningId::PlayerHealth), 1.0);
    }
}
