pub mod sky;

use bevy::prelude::*;

use sky::{advance_clock, setup_sky, update_sky_and_lighting, WorldClock};

pub struct AtmospherePlugin;

impl Plugin for AtmospherePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldClock>()
            .insert_resource(ClearColor(Color::srgb(0.68, 0.81, 0.90)))
            .insert_resource(AmbientLight {
                color: Color::srgb(0.84, 0.90, 0.96),
                brightness: 380.0,
            })
            .add_systems(Startup, setup_sky)
            .add_systems(Update, (advance_clock, update_sky_and_lighting).chain());
    }
}
