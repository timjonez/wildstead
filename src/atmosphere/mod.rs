pub mod ambient;
pub mod sky;
pub mod weather;

use bevy::prelude::*;

use ambient::{animate_ambient_particles, setup_ambient_particles};
use sky::{advance_clock, setup_sky, update_sky_and_lighting, WorldClock};
use weather::{animate_weather_particles, setup_weather_particles, update_weather, WeatherState};

pub struct AtmospherePlugin;

impl Plugin for AtmospherePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldClock>()
            .init_resource::<WeatherState>()
            .insert_resource(ClearColor(Color::srgb(0.68, 0.81, 0.90)))
            .insert_resource(AmbientLight {
                color: Color::srgb(0.84, 0.90, 0.96),
                brightness: 380.0,
            })
            .add_systems(
                Startup,
                (setup_sky, setup_weather_particles, setup_ambient_particles),
            )
            .add_systems(
                Update,
                (
                    advance_clock,
                    update_weather,
                    update_sky_and_lighting,
                    animate_weather_particles,
                    animate_ambient_particles,
                )
                    .chain(),
            );
    }
}
