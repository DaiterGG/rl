use bevy::prelude::*;

use crate::entities::{
    bullet::Bullet,
    health::Hp,
    hitbox::{CollisionResponse, Hitbox},
    map::Wall,
};

pub fn bullet_hits(
    mut bullets: Query<(Entity, &mut Bullet, &Transform, &Hitbox)>,
    mut targets: Query<(&Transform, &Hitbox, &mut Hp)>,
    walls: Query<(&Transform, &Hitbox), With<Wall>>,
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
    let first_center = first_position + first_hitbox.offset;
    let second_center = second_position + second_hitbox.offset;
    let offset = first_center - second_center;
    offset.x.abs() <= (first_hitbox.size.x + second_hitbox.size.x) / 2.0
        && offset.y.abs() <= (first_hitbox.size.y + second_hitbox.size.y) / 2.0
}
