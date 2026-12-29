mod atmosphere;
mod homestead;
mod player;
mod save;
mod ui;
mod wildlife;
mod world;

use bevy::prelude::*;

use atmosphere::AtmospherePlugin;
use homestead::HomesteadPlugin;
use player::PlayerPlugin;
use save::SavePlugin;
use ui::UiPlugin;
use wildlife::WildlifePlugin;
use world::WorldPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Wildstead".to_string(),
                resolution: (1280.0_f32, 720.0_f32).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            WorldPlugin,
            PlayerPlugin,
            AtmospherePlugin,
            WildlifePlugin,
            HomesteadPlugin,
            SavePlugin,
            UiPlugin,
        ))
        .run();
}
