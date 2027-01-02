use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameState {
    MainMenu,
    #[default]
    GameCombat,
}

#[derive(SubStates, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[source(GameState = GameState::GameCombat)]
pub enum CombatState {
    #[default]
    Combat,
    Buying,
}

#[derive(SubStates, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[source(GameState = GameState::GameCombat)]
pub enum PauseCombatState {
    #[default]
    LiveCombat,
    PauseCombat,
}

// TODO: Add buying-specific entities with DespawnOnExit(CombatState::Buying).
