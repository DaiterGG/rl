use bevy::prelude::*;
use bevy_inspector_egui::{
    DefaultInspectorConfigPlugin,
    bevy_egui::{EguiContext, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext, egui},
    bevy_inspector,
};

use super::{DebugScreen, DebugUi};

pub struct WorldInspectorUiPlugin;

impl Plugin for WorldInspectorUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((EguiPlugin::default(), DefaultInspectorConfigPlugin))
            .add_systems(
                EguiPrimaryContextPass,
                draw_world_inspector.run_if(view_tab_is_active),
            );
    }
}

fn view_tab_is_active(debug_ui: Res<DebugUi>) -> bool {
    debug_ui.panel_open && debug_ui.screen == DebugScreen::View
}

fn draw_world_inspector(world: &mut World) {
    let mut egui_context = world
        .query_filtered::<&mut EguiContext, With<PrimaryEguiContext>>()
        .single(world)
        .expect("EguiPlugin must provide a primary context")
        .clone();

    egui::Window::new("World Inspector")
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-6.0, 6.0))
        .default_size(egui::vec2(400.0, 600.0))
        .show(egui_context.get_mut(), |ui| {
            egui::ScrollArea::both().show(ui, |ui| {
                bevy_inspector::ui_for_world(world, ui);
            });
        });
}
