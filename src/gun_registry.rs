use crate::{
    bullet::InventoryBullet,
    bullet_registry::BulletKind,
    gun::{Gun, GunKind},
    inventory::Inventory,
};

pub fn assemble(kind: GunKind) -> (Gun, Inventory) {
    match kind {
        GunKind::Revolver => (
            Gun {
                kind,
                bullet: InventoryBullet::from_kind(BulletKind::Bullet44),
                shot_delay: 300.0,
                reload_delay: 2.0,
                base_reload_delay: 2.0,
                ..Gun::default()
            },
            Inventory::with_capacity(6),
        ),
        GunKind::Pistol => (
            Gun {
                kind,
                bullet: InventoryBullet::from_kind(BulletKind::Bullet44),
                shot_delay: 200.0,
                reload_delay: 1500.0,
                base_reload_delay: 1500.0,
                ..Gun::default()
            },
            Inventory::with_capacity(12),
        ),
        GunKind::Smg => (
            Gun {
                kind,
                bullet: InventoryBullet::from_kind(BulletKind::Bullet9),
                shot_delay: 50.0,
                reload_delay: 3000.0,
                base_reload_delay: 3000.0,
                ..Gun::default()
            },
            Inventory::with_capacity(25),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assembles_each_gun_with_its_configured_inventory() {
        for (kind, bullet_kind, capacity) in [
            (GunKind::Revolver, BulletKind::Bullet44, 6),
            (GunKind::Pistol, BulletKind::Bullet44, 12),
            (GunKind::Smg, BulletKind::Bullet9, 25),
        ] {
            let (gun, inventory) = assemble(kind);

            assert_eq!(gun.kind, kind);
            assert_eq!(gun.bullet.kind, bullet_kind);
            assert_eq!(inventory.len(), capacity);
            assert!(inventory.items().iter().all(Option::is_none));
        }
    }
}
