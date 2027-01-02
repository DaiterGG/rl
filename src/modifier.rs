use bevy::prelude::*;

use crate::game_state::GameState;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Modifier {
    pub kind: ModifierKind,
    pub state: ModifierState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierKind {
    Modifier1,
    Modifier2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModifierState {
    pub base_damage: f32,
    pub base_velocity: Vec2,
    pub hitbox_size: Vec2,
    pub shot_delay: f32,
    pub reload_delay: f32,
}

impl std::ops::Add for ModifierState {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            base_damage: self.base_damage + rhs.base_damage,
            base_velocity: self.base_velocity + rhs.base_velocity,
            hitbox_size: self.hitbox_size + rhs.hitbox_size,
            shot_delay: self.shot_delay + rhs.shot_delay,
            reload_delay: self.reload_delay + rhs.reload_delay,
        }
    }
}

impl std::iter::Sum for ModifierState {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::default(), std::ops::Add::add)
    }
}

pub fn spawn(commands: &mut Commands, kind: ModifierKind, state: ModifierState) -> Entity {
    commands
        .spawn((
            Name::new(format!("Modifier: {:?}", kind)),
            Modifier { kind, state },
            DespawnOnExit(GameState::GameCombat),
        ))
        .id()
}
