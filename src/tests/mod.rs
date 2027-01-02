mod close_after_one_second;
mod gun_front_layering;
mod player_wall_collision;
mod runner;
mod screenshots;
pub(super) mod simulation_time;

pub use runner::{install, requested_test};

#[test]
fn pistol_sprite_exists_in_configured_asset_root() {
    let pistol_sprite = std::path::Path::new(crate::ASSET_ROOT).join("sprites/guns/pistol.png");
    assert!(
        pistol_sprite.is_file(),
        "pistol sprite not found at {}",
        pistol_sprite.display()
    );
}
