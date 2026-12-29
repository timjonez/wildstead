pub mod controller;
pub mod interaction;

use bevy::prelude::*;

use controller::{handle_cursor_grab, player_look, player_move, spawn_player, CursorState};
use interaction::{
    draw_target_wireframe, handle_hotbar_selection, update_target_and_interact, SelectedBlock,
    TargetedBlock,
};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CursorState>()
            .init_resource::<SelectedBlock>()
            .init_resource::<TargetedBlock>()
            .add_systems(Startup, spawn_player)
            .add_systems(
                Update,
                (
                    handle_cursor_grab,
                    player_look,
                    player_move,
                    handle_hotbar_selection,
                    update_target_and_interact,
                    draw_target_wireframe,
                )
                    .chain(),
            );
    }
}
