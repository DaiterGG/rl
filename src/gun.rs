use bevy::prelude::*;

use crate::{
    bullet::{self, InventoryBullet},
    bullet_registry::BulletKind,
    gun_registry,
    input_events::{InputAction, InputState, MouseWorldPosition},
    inventory::{Inventory, Item},
    modifier::{Modifier, ModifierState},
    player::Player,
    player_inventory::PlayerInventory,
};

const SHOT_DELAY_SECONDS: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GunKind {
    Revolver,
    Pistol,
    Smg,
}

#[derive(Component)]
pub struct Gun {
    pub kind: GunKind,
    pub bullet: InventoryBullet,
    pub next_slot: usize,
    pub shot_delay: f32,
    pub reload_delay: f32, //todo: Implement reload behavior.
}

impl Default for Gun {
    fn default() -> Self {
        Self {
            kind: GunKind::Pistol,
            bullet: InventoryBullet::from_kind(BulletKind::Bullet44),
            next_slot: 0,
            shot_delay: 200.0,
            reload_delay: 1500.0,
        }
    }
}

impl Gun {
    pub fn shoot(
        &mut self,
        commands: &mut Commands,
        position: Vec2,
        target: Vec2,
        inventory: &Inventory,
        bullets: &Query<&InventoryBullet>,
        modifiers: &Query<&Modifier>,
    ) {
        let direction = (target - position).normalize_or_zero();
        if self.shot_delay > 0.0 || direction == Vec2::ZERO {
            return;
        }

        let item_count = inventory.items().len();
        if item_count == 0 {
            return;
        }

        let mut fire = 1;
        let mut modifier_state = ModifierState::default();
        let mut inventory_position = 0;

        while fire > 0 && inventory_position < item_count {
            let Some(item_slot) = inventory.items().get(self.next_slot).copied() else {
                break;
            };
            self.next_slot = (self.next_slot + 1) % item_count;
            inventory_position += 1;
            let Some(item_entity) = item_slot else {
                continue;
            };
            fire -= 1;

            if let Ok(bullet) = bullets.get(item_entity) {
                let mut bullet = *bullet;
                bullet.stats = bullet.stats + modifier_state;
                bullet::spawn(
                    commands,
                    bullet,
                    position,
                    direction * bullet.stats.base_velocity.length(),
                );
                self.shot_delay = SHOT_DELAY_SECONDS;
            } else {
                let modifier = modifiers
                    .get(item_entity)
                    .expect("A gun inventory item should be an InventoryBullet or Modifier");
                modifier_state = modifier_state + modifier.state;
                fire += 1;
            }
        }
    }
}

pub fn update(
    time: Res<Time>,
    input_state: Res<InputState>,
    mouse_world_position: Res<MouseWorldPosition>,
    inventories: Query<&PlayerInventory, With<Player>>,
    mut guns: Query<(&mut Gun, &Inventory, &GlobalTransform)>,
    bullets: Query<&InventoryBullet>,
    modifiers: Query<&Modifier>,
    mut commands: Commands,
) {
    let delta_seconds = time.delta_secs();

    for inventory in &inventories {
        let Some(gun_entity) = inventory.active_slots.iter().flatten().next() else {
            continue;
        };
        let (mut gun, inventory, global_transform) = guns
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
                inventory,
                &bullets,
                &modifiers,
            );
        }
    }
}

pub fn spawn(commands: &mut Commands, parent: Entity, kind: GunKind, position: Vec2) -> Entity {
    let (gun, mut inventory) = gun_registry::assemble(kind);
    let bullet_kind = gun.bullet.kind;
    let gun_entity = commands
        .spawn((
            gun,
            Transform::from_translation(position.extend(0.0)),
            ChildOf(parent),
        ))
        .id();

    for slot in 0..inventory.max_capacity() {
        let bullet_entity = commands
            .spawn((
                Item,
                InventoryBullet::from_kind(bullet_kind),
                ChildOf(gun_entity),
            ))
            .id();
        inventory
            .try_add(slot, bullet_entity)
            .expect("A gun inventory should fit its base bullets");
    }

    commands.entity(gun_entity).insert(inventory);
    gun_entity
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bullet_registry::BulletKind, inventory::Inventory};

    #[derive(Resource, Default)]
    struct SpawnedGun(Option<Entity>);

    fn spawn_test_gun(mut commands: Commands, mut spawned_gun: ResMut<SpawnedGun>) {
        let parent = commands.spawn_empty().id();
        spawned_gun.0 = Some(spawn(&mut commands, parent, GunKind::Pistol, Vec2::ZERO));
    }

    #[test]
    fn spawn_fills_gun_inventory_with_its_base_bullets() {
        let mut app = App::new();
        app.init_resource::<SpawnedGun>()
            .add_systems(Startup, spawn_test_gun);
        app.update();

        let world = app.world();
        let gun_entity = world.resource::<SpawnedGun>().0.unwrap();
        let inventory = world.get::<Inventory>(gun_entity).unwrap();

        assert_eq!(inventory.items().len(), inventory.max_capacity());
        for item_entity in inventory.items().iter().flatten() {
            assert!(world.get::<Item>(*item_entity).is_some());
            assert_eq!(
                world.get::<InventoryBullet>(*item_entity).unwrap().kind,
                BulletKind::Bullet44
            );
        }
    }

    fn shoot_test_gun(
        mut commands: Commands,
        mut guns: Query<(&mut Gun, &Inventory)>,
        bullets: Query<&InventoryBullet>,
        modifiers: Query<&Modifier>,
    ) {
        let (mut gun, inventory) = guns.single_mut().unwrap();
        gun.shot_delay = 0.0;
        gun.shoot(
            &mut commands,
            Vec2::ZERO,
            Vec2::X,
            inventory,
            &bullets,
            &modifiers,
        );
    }

    #[test]
    fn shooting_selects_inventory_bullets_in_a_loop() {
        let mut app = App::new();
        app.init_resource::<SpawnedGun>()
            .add_systems(Startup, spawn_test_gun);
        app.update();

        let gun_entity = app.world().resource::<SpawnedGun>().0.unwrap();
        let first_item = app.world().get::<Inventory>(gun_entity).unwrap().items()[0].unwrap();
        app.world_mut()
            .entity_mut(first_item)
            .insert(InventoryBullet::from_kind(BulletKind::Bullet55));
        app.add_systems(Update, shoot_test_gun);

        for _ in 0..=app
            .world()
            .get::<Inventory>(gun_entity)
            .unwrap()
            .max_capacity()
        {
            app.update();
        }

        let world = app.world_mut();
        let mut bullets = world.query::<&crate::bullet::RealBullet>();
        let fired_kinds: Vec<_> = bullets
            .iter(world)
            .map(|bullet| bullet.inventory_bullet.kind)
            .collect();

        assert_eq!(
            fired_kinds
                .iter()
                .filter(|kind| **kind == BulletKind::Bullet55)
                .count(),
            2
        );
        assert_eq!(
            fired_kinds
                .iter()
                .filter(|kind| **kind == BulletKind::Bullet44)
                .count(),
            11
        );
        assert_eq!(world.get::<Gun>(gun_entity).unwrap().next_slot, 1);
    }
}
