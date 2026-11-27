use bevy::prelude::*;

use crate::entities::{
    bullet::Bullet,
    enemy::Enemy,
    health::Hp,
    hitbox::Hitbox,
    player::Player,
    projectile::{Damage, Projectile},
};

pub fn projectile_hits(
    projectiles: Query<(&Projectile, &Transform, &Hitbox, &Damage)>,
    bullets: Query<(Entity, &Bullet, &Transform, &Hitbox)>,
    mut targets: Query<(
        &Transform,
        &Hitbox,
        &mut Hp,
        Option<&Player>,
        Option<&Enemy>,
    )>,
    mut commands: Commands,
) {
    for (projectile, projectile_transform, projectile_hitbox, damage) in &projectiles {
        for (target_transform, target_hitbox, mut hp, player, enemy) in &mut targets {
            let target_matches = if projectile.is_enemy {
                player.is_some()
            } else {
                enemy.is_some()
            };

            if target_matches
                && overlaps(
                    projectile_transform.translation.truncate(),
                    projectile_hitbox,
                    target_transform.translation.truncate(),
                    target_hitbox,
                )
            {
                hp.0 = hp.0.saturating_sub(damage.0);
            }
        }
    }

    for (bullet_entity, bullet, bullet_transform, bullet_hitbox) in &bullets {
        for (target_transform, target_hitbox, mut hp, _, enemy) in &mut targets {
            if enemy.is_some()
                && overlaps(
                    bullet_transform.translation.truncate(),
                    bullet_hitbox,
                    target_transform.translation.truncate(),
                    target_hitbox,
                )
            {
                hp.0 = hp.0.saturating_sub(bullet.damage);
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
    let first_center = first_position + first_hitbox.offset;
    let second_center = second_position + second_hitbox.offset;
    let offset = first_center - second_center;
    offset.x.abs() <= (first_hitbox.size.x + second_hitbox.size.x) / 2.0
        && offset.y.abs() <= (first_hitbox.size.y + second_hitbox.size.y) / 2.0
}
