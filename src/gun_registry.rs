use bevy::prelude::*;

use crate::{
    bullet::InventoryBullet,
    bullet_registry::BulletKind,
    gun::{Gun, GunKind, GunVisual},
    inventory::Inventory,
};

pub fn assemble(kind: GunKind) -> (Gun, Inventory) {
    match kind {
        GunKind::Revolver => (
            Gun {
                kind,
                bullet: InventoryBullet::from_kind(BulletKind::Bullet44),
                visual: None,
                ..Gun::default()
            },
            Inventory::with_capacity(6),
        ),
        GunKind::Pistol => (
            Gun {
                kind,
                bullet: InventoryBullet::from_kind(BulletKind::Bullet44),
                visual: Some(GunVisual {
                    image: "sprites/guns/pistol.png",
                    custom_size: Vec2::new(1.0, 0.55),
                }),
                ..Gun::default()
            },
            Inventory::with_capacity(12),
        ),
        GunKind::Smg => (
            Gun {
                kind,
                bullet: InventoryBullet::from_kind(BulletKind::Bullet9),
                visual: None,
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
    fn returns_visual_config_for_pistol() {
        let (gun, _) = assemble(GunKind::Pistol);
        let visual = gun.visual.expect("Pistol should have a visual");

        assert_eq!(visual.image, "sprites/guns/pistol.png");
        assert_eq!(visual.custom_size, Vec2::new(1.0, 0.55));
    }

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
