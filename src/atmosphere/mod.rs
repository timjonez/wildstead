use bevy::prelude::*;

pub struct AtmospherePlugin;

impl Plugin for AtmospherePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.68, 0.81, 0.90)))
            .insert_resource(AmbientLight {
                color: Color::srgb(0.84, 0.90, 0.96),
                brightness: 380.0,
            })
            .add_systems(Startup, setup_sunlight);
    }
}

fn setup_sunlight(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.96, 0.88),
            illuminance: 16_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(45.0, 75.0, 35.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
