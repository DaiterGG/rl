use std::collections::HashMap;

use bevy::prelude::*;

use super::hitbox::Hitbox;

#[derive(Component, Default)]
pub struct Velocity(pub Vec2);

impl Velocity {
    pub fn next_position(
        &self,
        position: Vec2,
        delta_seconds: f32,
        hitbox: &Hitbox,
        walls: &HashMap<IVec2, Entity>,
    ) -> Vec2 {
        let movement = self.0 * delta_seconds;
        Self::clamp_position_to_walls(position + movement, movement, hitbox, walls)
    }

    pub fn separate_pair(
        first_position: &mut Vec2,
        first_hitbox: &Hitbox,
        second_position: &mut Vec2,
        second_hitbox: &Hitbox,
    ) {
        let first_center = *first_position + first_hitbox.offset;
        let second_center = *second_position + second_hitbox.offset;
        let between_centers = second_center - first_center;
        let distance = between_centers.length();
        let minimum_distance = first_hitbox.size.length() / 2.0 + second_hitbox.size.length() / 2.0;

        if distance >= minimum_distance {
            return;
        }

        let direction = if distance > f32::EPSILON {
            between_centers / distance
        } else {
            Vec2::X
        };
        let push = direction * ((minimum_distance - distance) / 2.0);
        *first_position -= push;
        *second_position += push;
    }

    pub fn clamp_position_to_walls(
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
