use bevy::prelude::*;

use crate::{
    bullet::{self, InventoryBullet},
    bullet_registry::BulletKind,
    game_state::GameState,
    gun_registry,
    input_events::{InputAction, InputState, MouseWorldPosition},
    inventory::{Inventory, Item},
    modifier::{Modifier, ModifierState},
    player::Player,
    player_animation::Hand,
    player_inventory::PlayerInventory,
};

const GUN_VISUAL_DEPTH_OFFSET: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GunKind {
    Revolver,
    Pistol,
    Smg,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GunVisual {
    pub image: &'static str,
    pub custom_size: Vec2,
}

#[derive(Component)]
pub struct Gun {
    pub kind: GunKind,
    pub bullet: InventoryBullet,
    pub visual: Option<GunVisual>,
    pub next_slot: usize,
    pub shot_timer: f32,
    pub reload_timer: f32,
    pub reloading: bool,
}

impl Default for Gun {
    fn default() -> Self {
        Self {
            kind: GunKind::Pistol,
            bullet: InventoryBullet::from_kind(BulletKind::Bullet44),
            visual: None,
            next_slot: 0,
            shot_timer: 0.0,
            reload_timer: 0.0,
            reloading: false,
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
        if self.reloading || self.shot_timer > 0.0 || direction == Vec2::ZERO {
            return;
        }

        let inventory_length = inventory.items().len();

        let mut fire = 1;
        let mut modifier_state = ModifierState::default();

        while fire > 0 && self.next_slot < inventory_length {
            let current_slot = self.next_slot;
            let Some(item) = inventory
                .items()
                .get(current_slot)
                .expect("Shot was out of bounds")
            else {
                self.next_slot = current_slot + 1;
                continue;
            };

            if let Ok(bullet) = bullets.get(*item) {
                let mut bullet = *bullet;
                bullet.stats = bullet.stats + modifier_state;

                bullet::spawn(
                    commands,
                    bullet,
                    position,
                    direction * bullet.stats.base_velocity.length(),
                );
                self.apply_delays(bullet.stats);
                modifier_state = ModifierState::default();
                fire -= 1;
            } else if let Ok(modifier) = modifiers.get(*item) {
                modifier_state = modifier_state + modifier.state;
            } else {
                todo!("")
            }
            self.next_slot = current_slot + 1;
        }
        self.apply_delays(modifier_state);
        if self.next_slot >= inventory_length {
            self.next_slot = 0;
            self.reloading = true;
        }
    }

    fn apply_delays(&mut self, modifier_state: ModifierState) {
        self.shot_timer += modifier_state.shot_delay.max(0.0);
        self.reload_timer += modifier_state.reload_delay.max(0.0);
    }
}

pub fn update(
    time: Res<Time<Fixed>>,
    input_state: Res<InputState>,
    mouse_world_position: Res<MouseWorldPosition>,
    inventories: Query<&PlayerInventory, With<Player>>,
    mut guns: Query<(&mut Gun, &Inventory, &Transform, &ChildOf)>,
    players: Query<&Transform, With<Player>>,
    bullets: Query<&InventoryBullet>,
    modifiers: Query<&Modifier>,
    mut commands: Commands,
) {
    let delta_seconds = time.delta_secs();

    for inventory in &inventories {
        let Some(gun_entity) = inventory.active_slots.iter().flatten().next() else {
            continue;
        };
        let (mut gun, inventory, gun_transform, parent) = guns
            .get_mut(*gun_entity)
            .expect("An occupied inventory slot should reference a Gun");
        let player_transform = players
            .get(parent.parent())
            .expect("An equipped Gun should be parented to a Player");

        gun.shot_timer = (gun.shot_timer - delta_seconds).max(0.0);
        if gun.reloading {
            gun.reload_timer = (gun.reload_timer - delta_seconds).max(0.0);
        }
        if gun.reload_timer == 0.0 {
            gun.reloading = false;
        }
        if input_state.is_pressed(InputAction::Attack)
            && let Some(target) = mouse_world_position.0
        {
            gun.shoot(
                &mut commands,
                player_transform
                    .transform_point(gun_transform.translation)
                    .truncate(),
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
            Name::new(format!("Gun: {kind:?}")),
            DespawnOnExit(GameState::GameCombat),
            gun,
            Visibility::Hidden,
            Transform::from_translation(position.extend(0.0)),
            ChildOf(parent),
        ))
        .id();

    for slot in 0..inventory.len() {
        let bullet_entity = commands
            .spawn((
                Name::new(format!("Gun Inventory Bullet {slot}")),
                DespawnOnExit(GameState::GameCombat),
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

pub fn spawn_visuals(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    guns: Query<(Entity, &Gun), Added<Gun>>,
) {
    for (entity, gun) in &guns {
        if let Some(visual) = gun.visual {
            commands.entity(entity).insert(Sprite {
                image: asset_server.load(visual.image),
                custom_size: Some(visual.custom_size),
                ..default()
            });
        }
    }
}

pub fn update_visuals(
    inventories: Query<(&PlayerInventory, &Children), With<Player>>,
    mut guns: Query<(Entity, &mut Transform, &mut Visibility), With<Gun>>,
    indicators: Query<&Transform, (With<Hand>, Without<Gun>)>,
) {
    for (inventory, children) in &inventories {
        let selected_gun = inventory
            .active_slots
            .get(inventory.selected_slot)
            .copied()
            .flatten();
        let indicator_transform = children.iter().find_map(|child| indicators.get(child).ok());

        for child in children.iter() {
            let Ok((entity, mut transform, mut visibility)) = guns.get_mut(child) else {
                continue;
            };

            if Some(entity) == selected_gun
                && let Some(indicator_transform) = indicator_transform
            {
                transform.translation =
                    indicator_transform.translation - Vec3::Z * GUN_VISUAL_DEPTH_OFFSET;
                *visibility = Visibility::Visible;
            } else {
                *visibility = Visibility::Hidden;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        bullet_registry::BulletKind, inventory::Inventory, player::Player, player_animation::Hand,
        player_inventory::PlayerInventory,
    };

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

        assert_eq!(inventory.items().len(), inventory.len());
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
    fn reloading_prevents_shooting() {
        let mut app = App::new();
        app.init_resource::<SpawnedGun>()
            .add_systems(Startup, spawn_test_gun);
        app.update();

        let gun_entity = app.world().resource::<SpawnedGun>().0.unwrap();
        app.add_systems(Update, shoot_test_gun);
        app.update();

        let world = app.world_mut();
        let mut bullets = world.query::<&crate::bullet::RealBullet>();
        assert_eq!(bullets.iter(world).count(), 0);
        assert_eq!(world.get::<Gun>(gun_entity).unwrap().next_slot, 0);
    }

    #[test]
    fn selected_gun_tracks_hand_depth_around_player() {
        let mut app = App::new();
        app.add_systems(Update, update_visuals);

        let player = app
            .world_mut()
            .spawn((Player, PlayerInventory::default()))
            .id();
        let gun = app
            .world_mut()
            .spawn((
                Gun::default(),
                Transform::default(),
                Visibility::Hidden,
                ChildOf(player),
            ))
            .id();
        app.world_mut().entity_mut(player).insert(PlayerInventory {
            active_slots: [Some(gun), None],
            ..default()
        });
        let hand = app
            .world_mut()
            .spawn((Hand, Transform::from_xyz(0.0, 0.0, -0.1), ChildOf(player)))
            .id();

        app.update();

        assert_eq!(
            app.world().get::<Transform>(gun).unwrap().translation.z,
            -0.1 - GUN_VISUAL_DEPTH_OFFSET
        );
        assert!(app.world().get::<Transform>(gun).unwrap().translation.z < 0.0);
        assert_eq!(
            *app.world().get::<Visibility>(gun).unwrap(),
            Visibility::Visible
        );

        app.world_mut()
            .get_mut::<Transform>(hand)
            .unwrap()
            .translation
            .z = 0.1;
        app.update();

        assert!(app.world().get::<Transform>(gun).unwrap().translation.z > 0.0);
    }
}
