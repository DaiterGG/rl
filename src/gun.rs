use bevy::prelude::*;

use crate::{
    bullet::{self, BulletKind},
    collision::CollisionType,
    hitbox::{CollisionShape, Hitbox},
    input_events::{InputAction, InputState, MouseWorldPosition},
    inventory::Inventory,
    player::Player,
    player_inventory::PlayerInventory,
};

const SHOT_DELAY_SECONDS: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GunKind {
    Pistol,
}

impl GunKind {
    pub fn base_bullet_kind(self) -> BulletKind {
        match self {
            Self::Pistol => BulletKind::Bullet,
        }
    }

    pub fn base_inventory_capacity(self) -> usize {
        match self {
            Self::Revolver => 6,Self::Pistor => 12,Self::SMG => 25,
        }
    }
}

#[derive(Component)]
pub struct Gun {
    pub kind: GunKind,
    pub shot_delay: f32,
    pub reload_delay: f32, //todo: Implement reload behavior.
}

impl Gun {
    pub fn shoot(&mut self, commands: &mut Commands, position: Vec2, target: Vec2) {
        let direction = (target - position).normalize_or_zero();
        if self.shot_delay > 0.0 || direction == Vec2::ZERO {
            return;
        }

        let bullet_kind = self.kind.base_bullet_kind();
        let bullet_stats = bullet_kind.stats();
        bullet::spawn(
            commands,
            bullet_kind,
            bullet_stats.base_damage,
            position,
            direction * bullet_stats.base_velocity.length(),
            Hitbox {
                kind: CollisionType::Bullet,
                shape: CollisionShape::Rectangle {
                    size: bullet_stats.hitbox_size,
                },
                offset: Vec2::ZERO,
            },
        );
        self.shot_delay = SHOT_DELAY_SECONDS;
    }
}

pub fn update(
    time: Res<Time>,
    input_state: Res<InputState>,
    mouse_world_position: Res<MouseWorldPosition>,
    inventories: Query<&PlayerInventory, With<Player>>,
    mut guns: Query<(&mut Gun, &GlobalTransform)>,
    mut commands: Commands,
) {
    let delta_seconds = time.delta_secs();

    for inventory in &inventories {
        let Some(gun_entity) = inventory.slots.iter().flatten().next() else {
            continue;
        };
        let (mut gun, global_transform) = guns
            .get_mut(*gun_entity)
            .expect("An occupied inventory slot should reference a Gun");

        gun.shot_delay = (gun.shot_delay - delta_seconds).max(0.0);
        if input_state.is_pressed(InputAction::Attack)
            && let Some(target) = mouse_world_position.0
        {
            gun.shoot(
                &mut commands,
                global_transform.translation().truncate(),
                target,
            );
        }
    }
}

pub fn spawn(commands: &mut Commands, parent: Entity, kind: GunKind, position: Vec2) -> Entity {
    commands
        .spawn((
            Gun {
                kind,
                shot_delay: 0.0,
                reload_delay: 0.0,
            },
            Inventory::with_capacity(kind.base_
        base_inventory_capacity()),
            Transform::from_translation(position.extend(0.0)),
            ChildOf(parent),
        ))
        .id()
}
