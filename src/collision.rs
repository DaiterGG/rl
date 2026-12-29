use bevy::prelude::*;

use crate::{
    bullet::Bullet, enemy::Enemy, health::Hp, hitbox::Hitbox, map::Wall, player::Player,
    velocity::Velocity,
};

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollisionType {
    Wall,
    Enemy,
    Player,
    Bullet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollisionShape {
    Rectangle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollisionResponse {
    None,
    Block,
    Push,
    Damage,
}

impl CollisionType {
    pub fn response_to(self, other: Self) -> CollisionResponse {
        const TABLE: [[CollisionResponse; 4]; 4] = [
            // Wall, Enemy, Player, Bullet
            [
                CollisionResponse::None,
                CollisionResponse::Block,
                CollisionResponse::Block,
                CollisionResponse::Block,
            ],
            [
                CollisionResponse::Block,
                CollisionResponse::None,
                CollisionResponse::Push,
                CollisionResponse::None,
            ],
            [
                CollisionResponse::Block,
                CollisionResponse::Push,
                CollisionResponse::None,
                CollisionResponse::None,
            ],
            [
                CollisionResponse::Block,
                CollisionResponse::Damage,
                CollisionResponse::None,
                CollisionResponse::None,
            ],
        ];

        TABLE[self as usize][other as usize]
    }
}

type PlayerPushQuery<'w, 's> =
    Query<'w, 's, (&'static Transform, &'static Hitbox, &'static mut Velocity), With<Player>>;
type EnemyPushQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static Hitbox, &'static mut Velocity),
    (With<Enemy>, Without<Player>),
>;
type BulletHitQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Bullet,
        &'static Transform,
        &'static Hitbox,
    ),
>;
type TargetHitQuery<'w, 's> = Query<'w, 's, (&'static Transform, &'static Hitbox, &'static mut Hp)>;
type WallHitQuery<'w, 's> = Query<'w, 's, (&'static Transform, &'static Hitbox), With<Wall>>;

pub fn resolve_entity_pushes(
    time: Res<Time>,
    mut players: PlayerPushQuery,
    mut enemies: EnemyPushQuery,
) {
    let delta_seconds = time.delta_secs();
    if delta_seconds <= f32::EPSILON {
        return;
    }

    let (player_transform, player_hitbox, mut player_velocity) = players
        .single_mut()
        .expect("Expected exactly one Player component");
    let player_center = player_transform.translation.truncate()
        + player_velocity.0 * delta_seconds
        + player_hitbox.offset;
    let player_radius = player_hitbox.size.length() / 2.0;

    for (enemy_transform, enemy_hitbox, mut enemy_velocity) in &mut enemies {
        if player_hitbox.kind.response_to(enemy_hitbox.kind) != CollisionResponse::Push {
            continue;
        }

        let enemy_center = enemy_transform.translation.truncate()
            + enemy_velocity.0 * delta_seconds
            + enemy_hitbox.offset;
        let between_centers = enemy_center - player_center;
        let distance = between_centers.length();
        let minimum_distance = player_radius + enemy_hitbox.size.length() / 2.0;

        if distance >= minimum_distance {
            continue;
        }

        let direction = if distance > f32::EPSILON {
            between_centers / distance
        } else {
            Vec2::X
        };
        Velocity::resolve_push(
            &mut player_velocity,
            &mut enemy_velocity,
            direction,
            minimum_distance - distance,
            delta_seconds,
        );
    }
}

pub fn bullet_hits(
    mut bullets: BulletHitQuery,
    mut targets: TargetHitQuery,
    walls: WallHitQuery,
    mut commands: Commands,
) {
    for (bullet_entity, mut bullet, bullet_transform, bullet_hitbox) in &mut bullets {
        let mut hit = false;
        for (target_transform, target_hitbox, mut hp) in &mut targets {
            if bullet_hitbox.kind.response_to(target_hitbox.kind) == CollisionResponse::Damage
                && overlaps(
                    bullet_transform.translation.truncate(),
                    bullet_hitbox,
                    target_transform.translation.truncate(),
                    target_hitbox,
                )
            {
                hp.0 = hp.0.saturating_sub(bullet.damage);
                bullet.on_hit();
                commands.entity(bullet_entity).despawn();
                hit = true;
                break;
            }
        }

        if hit {
            continue;
        }

        for (wall_transform, wall_hitbox) in &walls {
            if bullet_hitbox.kind.response_to(wall_hitbox.kind) == CollisionResponse::Block
                && overlaps(
                    bullet_transform.translation.truncate(),
                    bullet_hitbox,
                    wall_transform.translation.truncate(),
                    wall_hitbox,
                )
            {
                bullet.on_hit();
                commands.entity(bullet_entity).despawn();
                break;
            }
        }
    }
}

fn overlaps(
    first_position: Vec2,
    first_hitbox: &Hitbox,
    second_position: Vec2,
    second_hitbox: &Hitbox,
) -> bool {
    match (first_hitbox.shape, second_hitbox.shape) {
        (CollisionShape::Rectangle, CollisionShape::Rectangle) => {
            let first_center = first_position + first_hitbox.offset;
            let second_center = second_position + second_hitbox.offset;
            let offset = first_center - second_center;
            offset.x.abs() <= (first_hitbox.size.x + second_hitbox.size.x) / 2.0
                && offset.y.abs() <= (first_hitbox.size.y + second_hitbox.size.y) / 2.0
        }
    }
}
