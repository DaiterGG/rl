use bevy::prelude::*;

use crate::{
    collision::CollisionType,
    game_state::GameState,
    health::Hp,
    hitbox::{CollisionShape, Hitbox},
    map::Spawner,
    velocity::Velocity,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Creep,
    Launcher,
}

#[derive(Component)]
pub struct Enemy {
    pub kind: EnemyKind,
}

impl Enemy {
    pub fn on_death(&self, spawner: &mut Spawner) {
        spawner.register_enemy_death();
    }
}

pub fn spawn(commands: &mut Commands, kind: EnemyKind, position: Vec2) -> Entity {
    let entity = commands
        .spawn((
            Name::new(match kind {
                EnemyKind::Creep => "Creep Enemy",
                EnemyKind::Launcher => "Launcher Enemy",
            }),
            DespawnOnExit(GameState::GameCombat),
            Enemy { kind },
            Hp(1.0),
            Hitbox {
                kind: CollisionType::Enemy,
                shape: CollisionShape::Rectangle { size: Vec2::ONE },
                offset: Vec2::ZERO,
            },
            Transform::from_translation(position.extend(0.0)),
            Velocity(Vec2::ZERO),
            Sprite::default(),
        ))
        .id();

    match kind {
        EnemyKind::Creep => {
            //todo: Add creep-specific components and data.
        }
        EnemyKind::Launcher => {
            //todo: Add launcher-specific components and data.
        }
    }

    entity
}
