use std::collections::HashMap;

use bevy::prelude::*;

use crate::{
    collision::{CollisionResponse, CollisionType, clamp_to_walls, wall_overlaps},
    debug::DebugUi,
    hitbox::Hitbox,
    map::Map,
    player::Player,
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
        wall_collision_enabled: bool,
    ) -> Vec2 {
        let movement = self.0 * delta_seconds;
        if !wall_collision_enabled
            || hitbox.kind.response_to(CollisionType::Wall) != CollisionResponse::Block
        {
            return position + movement;
        }

        let position = position + movement;
        let mut overlapping_walls = find_overlapping_walls(walls, position, hitbox);
        overlapping_walls.sort_by_key(|wall| (wall.x, wall.y));

        clamp_to_walls(position, movement, hitbox, &overlapping_walls)
    }
}

pub fn integrate(
    time: Res<Time<Fixed>>,
    debug_ui: Res<DebugUi>,
    maps: Query<&Map>,
    mut movers: Query<(&mut Transform, &Velocity, &Hitbox, Option<&Player>)>,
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
    for (mut transform, velocity, hitbox, player) in &mut movers {
        let position = velocity.next_position(
            transform.translation.truncate(),
            delta_seconds,
            hitbox,
            map.wall_entities(),
            player.is_none() || debug_ui.player_wall_collision_enabled,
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
    let half_size = hitbox.size() / 2.0 + Vec2::splat(0.5);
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
