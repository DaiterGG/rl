use std::collections::HashMap;

use bevy::prelude::*;

use crate::{
    hitbox::{CollisionResponse, Hitbox, HitboxKind},
    map::Map,
};

#[derive(Component, Default)]
pub struct Velocity(pub Vec2);

impl Velocity {
    pub fn resolve_push(
        first: &mut Self,
        second: &mut Self,
        direction: Vec2,
        penetration: f32,
        delta_seconds: f32,
    ) {
        let velocity_change = direction * (penetration / (2.0 * delta_seconds));
        first.0 -= velocity_change;
        second.0 += velocity_change;
    }

    pub fn next_position(
        &self,
        position: Vec2,
        delta_seconds: f32,
        hitbox: &Hitbox,
        walls: &HashMap<IVec2, Entity>,
    ) -> Vec2 {
        let movement = self.0 * delta_seconds;
        if hitbox.kind.response_to(HitboxKind::Wall) != CollisionResponse::Block {
            return position + movement;
        }

        Self::clamp_position_to_walls(position + movement, movement, hitbox, walls)
    }

    fn clamp_position_to_walls(
        position: Vec2,
        movement: Vec2,
        hitbox: &Hitbox,
        walls: &HashMap<IVec2, Entity>,
    ) -> Vec2 {
        let mut overlapping_walls = find_overlapping_walls(walls, position, hitbox);
        overlapping_walls.sort_by_key(|wall| (wall.x, wall.y));

        clamp_to_walls(position, movement, hitbox, &overlapping_walls)
    }
}

pub fn integrate(
    time: Res<Time>,
    maps: Query<&Map>,
    mut movers: Query<(&mut Transform, &Velocity, &Hitbox)>,
) {
    let mut maps = maps.iter();
    let Some(map) = maps.next() else {
        return;
    };

    assert!(
        maps.next().is_none(),
        "Expected at most one Map component, found multiple"
    );

    let delta_seconds = time.delta_secs();
    for (mut transform, velocity, hitbox) in &mut movers {
        let position = velocity.next_position(
            transform.translation.truncate(),
            delta_seconds,
            hitbox,
            &map.walls,
        );
        transform.translation.x = position.x;
        transform.translation.y = position.y;
    }
}

fn find_overlapping_walls(
    walls: &HashMap<IVec2, Entity>,
    position: Vec2,
    hitbox: &Hitbox,
) -> Vec<IVec2> {
    let hitbox_center = position + hitbox.offset;
    let half_size = hitbox.size / 2.0 + Vec2::splat(0.5);
    let mut min_x = (hitbox_center.x - half_size.x).floor() as i32 + 1;
    let mut max_x = (hitbox_center.x + half_size.x).ceil() as i32 - 1;
    let mut min_y = (hitbox_center.y - half_size.y).floor() as i32 + 1;
    let mut max_y = (hitbox_center.y + half_size.y).ceil() as i32 - 1;

    if max_x == min_x {
        max_x += 1;
    }
    if max_y == min_y {
        max_y += 1;
    }

    let mut overlapping_walls = Vec::new();

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let wall = IVec2::new(x, y);
            if walls.get(&wall).is_some() && wall_overlaps(position, hitbox, wall) {
                overlapping_walls.push(wall);
            }
        }
    }

    overlapping_walls
}

fn wall_overlaps(position: Vec2, hitbox: &Hitbox, wall: IVec2) -> bool {
    let hitbox_center = position + hitbox.offset;
    let wall_center = Vec2::new(wall.x as f32, wall.y as f32);
    let half_size = hitbox.size / 2.0 + Vec2::splat(0.5);
    (hitbox_center.x - wall_center.x).abs() < half_size.x
        && (hitbox_center.y - wall_center.y).abs() < half_size.y
}

fn clamp_to_walls(mut position: Vec2, movement: Vec2, hitbox: &Hitbox, walls: &[IVec2]) -> Vec2 {
    let half_size = hitbox.size / 2.0;

    for wall in walls {
        if !wall_overlaps(position, hitbox, *wall) {
            continue;
        }

        let wall_center = Vec2::new(wall.x as f32, wall.y as f32);
        let hitbox_center = position + hitbox.offset;
        let overlap_x = half_size.x + 0.5 - (hitbox_center.x - wall_center.x).abs();
        let overlap_y = half_size.y + 0.5 - (hitbox_center.y - wall_center.y).abs();

        let clamp_x = overlap_x < overlap_y
            || (overlap_x == overlap_y && movement.x.abs() >= movement.y.abs());

        if clamp_x {
            let side = if hitbox_center.x < wall_center.x {
                -1.0
            } else if hitbox_center.x > wall_center.x {
                1.0
            } else if movement.x > 0.0 {
                -1.0
            } else {
                1.0
            };
            position.x = wall_center.x + side * (half_size.x + 0.5) - hitbox.offset.x;
        } else {
            let side = if hitbox_center.y < wall_center.y {
                -1.0
            } else if hitbox_center.y > wall_center.y {
                1.0
            } else if movement.y > 0.0 {
                -1.0
            } else {
                1.0
            };
            position.y = wall_center.y + side * (half_size.y + 0.5) - hitbox.offset.y;
        }
    }

    position
}
