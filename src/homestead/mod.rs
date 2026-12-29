pub mod campfire;
pub mod crafting;
pub mod farming;
pub mod inventory;

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, PrimaryWindow};

use crate::player::controller::CursorState;

use campfire::{
    animate_placed_lights_and_smoke, handle_eat_shortcut, setup_smoke_assets, tick_cozy_toast,
    update_homestead_stats, HomesteadStats, PlacedLightSources,
};
use crafting::{CozyToast, CraftingMenuState};
use farming::{grow_farm_crops, FarmPlots};
use inventory::Inventory;

pub struct HomesteadPlugin;

impl Plugin for HomesteadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Inventory>()
            .init_resource::<HomesteadStats>()
            .init_resource::<PlacedLightSources>()
            .init_resource::<CraftingMenuState>()
            .init_resource::<CozyToast>()
            .init_resource::<FarmPlots>()
            .add_systems(Startup, setup_smoke_assets)
            .add_systems(
                Update,
                (
                    toggle_crafting_menu,
                    update_homestead_stats,
                    animate_placed_lights_and_smoke,
                    grow_farm_crops,
                    handle_eat_shortcut,
                    tick_cozy_toast,
                ),
            );
    }
}

fn toggle_crafting_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut crafting: ResMut<CraftingMenuState>,
    mut cursor: ResMut<CursorState>,
    mut window_query: Query<&mut Window, With<PrimaryWindow>>,
) {
    let toggle = keys.just_pressed(KeyCode::KeyC) || keys.just_pressed(KeyCode::KeyE);
    let close_with_esc = crafting.open && keys.just_pressed(KeyCode::Escape);

    if !toggle && !close_with_esc {
        return;
    }

    crafting.open = if close_with_esc { false } else { !crafting.open };

    if let Ok(mut window) = window_query.get_single_mut() {
        if crafting.open {
            window.cursor_options.grab_mode = CursorGrabMode::None;
            window.cursor_options.visible = true;
            cursor.captured = false;
        } else {
            window.cursor_options.grab_mode = CursorGrabMode::Locked;
            window.cursor_options.visible = false;
            cursor.captured = true;
        }
    }
}
