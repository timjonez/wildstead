use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::homestead::crafting::{CozyToast, CraftingMenuState};
use crate::player::controller::PlayerCamera;

use super::weather::WeatherState;

const SKY_BODY_DISTANCE: f32 = 175.0;
const STAR_DISTANCE: f32 = 190.0;
const STAR_COUNT: usize = 160;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub const fn display_name(self) -> &'static str {
        match self {
            Season::Spring => "Spring",
            Season::Summer => "Summer",
            Season::Autumn => "Autumn",
            Season::Winter => "Winter",
        }
    }

    pub const fn from_index(idx: u32) -> Self {
        match idx % 4 {
            0 => Season::Spring,
            1 => Season::Summer,
            2 => Season::Autumn,
            _ => Season::Winter,
        }
    }

    /// Subtle natural daylight tint multiplier per season.
    pub const fn light_tint(self) -> Vec3 {
        match self {
            Season::Spring => Vec3::new(0.98, 1.0, 0.97),
            Season::Summer => Vec3::new(1.0, 0.99, 0.95),
            Season::Autumn => Vec3::new(1.03, 0.94, 0.86),
            Season::Winter => Vec3::new(0.92, 0.96, 1.04),
        }
    }
}

#[derive(Resource)]
pub struct WorldClock {
    /// Normalized time of day in `[0.0, 1.0)`:
    /// `0.0` = midnight, `0.25` = sunrise, `0.50` = noon, `0.75` = sunset.
    pub time_of_day: f32,
    pub day: u32,
    pub day_length_secs: f32,
    pub season_offset: u32,
}

impl Default for WorldClock {
    fn default() -> Self {
        Self {
            time_of_day: 0.32, // Crisp morning (~07:40)
            day: 1,
            day_length_secs: 600.0, // 10 real minutes per full day
            season_offset: 0,
        }
    }
}

impl WorldClock {
    pub fn season(&self) -> Season {
        let cycle = (self.day.saturating_sub(1) / 3) + self.season_offset;
        Season::from_index(cycle)
    }
    /// Sun elevation angle in radians (`0` at sunrise, `PI/2` at noon, `PI` at sunset).
    pub fn sun_angle(&self) -> f32 {
        (self.time_of_day - 0.25) * TAU
    }

    /// Direction pointing *from* the world *toward* the sun.
    pub fn sun_direction(&self) -> Vec3 {
        let angle = self.sun_angle();
        // Slight seasonal tilt along Z so sun arcs gracefully across the southern sky.
        Vec3::new(angle.cos(), angle.sin(), 0.32).normalize()
    }

    /// Smooth `0.0` (deep night) to `1.0` (full day).
    pub fn daylight_factor(&self) -> f32 {
        let elevation = self.sun_direction().y;
        ((elevation + 0.14) / 0.38).clamp(0.0, 1.0)
    }

    /// Peaks near `1.0` at sunrise and sunset.
    pub fn golden_hour_factor(&self) -> f32 {
        let elevation = self.sun_direction().y;
        (1.0 - (elevation / 0.24).abs()).clamp(0.0, 1.0)
    }

    pub fn phase_name(&self) -> &'static str {
        let h = self.time_of_day * 24.0;
        if h < 5.0 || h >= 21.5 {
            "Night"
        } else if h < 7.5 {
            "Dawn"
        } else if h < 11.5 {
            "Morning"
        } else if h < 16.5 {
            "Afternoon"
        } else if h < 19.5 {
            "Golden Hour"
        } else {
            "Dusk"
        }
    }

    pub fn formatted_time(&self) -> String {
        let total_minutes = (self.time_of_day * 24.0 * 60.0).floor() as u32 % (24 * 60);
        let hours = total_minutes / 60;
        let minutes = total_minutes % 60;
        format!(
            "{} • Day {} • {:02}:{:02} ({})",
            self.season().display_name(),
            self.day,
            hours,
            minutes,
            self.phase_name()
        )
    }
}

#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct SkySun;

#[derive(Component)]
pub struct SkyMoon;

#[derive(Component)]
pub struct StarDome;

#[derive(Resource)]
pub struct StarMaterial(pub Handle<StandardMaterial>);

pub fn setup_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Primary directional sun/moon light
    commands.spawn((
        SunLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.96, 0.88),
            illuminance: 16_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(45.0, 75.0, 35.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Unlit sun disc
    let sun_mesh = meshes.add(Cuboid::new(11.0, 11.0, 1.0));
    let sun_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.95, 0.78),
        emissive: LinearRgba::rgb(2.6, 2.2, 1.4),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    commands.spawn((
        SkySun,
        Mesh3d(sun_mesh),
        MeshMaterial3d(sun_mat),
        Transform::default(),
    ));

    // Unlit moon disc
    let moon_mesh = meshes.add(Cuboid::new(8.5, 8.5, 1.0));
    let moon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.90, 0.98),
        emissive: LinearRgba::rgb(0.85, 0.92, 1.15),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    commands.spawn((
        SkyMoon,
        Mesh3d(moon_mesh),
        MeshMaterial3d(moon_mat),
        Transform::default(),
    ));

    // Starfield dome parent
    let star_mesh = meshes.add(Cuboid::new(0.85, 0.85, 0.85));
    let star_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.95, 0.97, 1.0, 0.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    commands.insert_resource(StarMaterial(star_mat.clone()));

    let mut rng = StdRng::seed_from_u64(90_210);
    commands
        .spawn((StarDome, Transform::default(), Visibility::default()))
        .with_children(|parent| {
            for _ in 0..STAR_COUNT {
                // Upper hemisphere stars
                let theta = rng.gen_range(0.0..TAU);
                let phi = rng.gen_range(0.08..(PI * 0.49));
                let dir = Vec3::new(
                    phi.cos() * theta.cos(),
                    phi.sin(),
                    phi.cos() * theta.sin(),
                );
                let scale = rng.gen_range(0.55..1.35);
                parent.spawn((
                    Mesh3d(star_mesh.clone()),
                    MeshMaterial3d(star_mat.clone()),
                    Transform::from_translation(dir * STAR_DISTANCE)
                        .with_scale(Vec3::splat(scale)),
                ));
            }
        });
}

pub fn advance_clock(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    crafting: Res<CraftingMenuState>,
    mut clock: ResMut<WorldClock>,
    mut toast: ResMut<CozyToast>,
) {
    let mut dt_days = time.delta_secs() / clock.day_length_secs;

    if !crafting.open && keys.just_pressed(KeyCode::KeyN) {
        clock.season_offset = (clock.season_offset + 1) % 4;
        toast.show(format!("Season: {}", clock.season().display_name()));
    }

    // Optional debug/photo controls: hold ] to fast-forward, [ to rewind.
    if keys.pressed(KeyCode::BracketRight) {
        dt_days = time.delta_secs() * 0.09;
    } else if keys.pressed(KeyCode::BracketLeft) {
        dt_days = -time.delta_secs() * 0.09;
    }

    clock.time_of_day += dt_days;
    while clock.time_of_day >= 1.0 {
        clock.time_of_day -= 1.0;
        clock.day += 1;
    }
    while clock.time_of_day < 0.0 {
        clock.time_of_day += 1.0;
        clock.day = clock.day.saturating_sub(1).max(1);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_sky_and_lighting(
    clock: Res<WorldClock>,
    weather: Res<WeatherState>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<AmbientLight>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    star_mat: Res<StarMaterial>,
    mut sun_light_q: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut sun_disc_q: Query<&mut Transform, (With<SkySun>, Without<SunLight>, Without<SkyMoon>, Without<StarDome>)>,
    mut moon_disc_q: Query<&mut Transform, (With<SkyMoon>, Without<SunLight>, Without<SkySun>, Without<StarDome>)>,
    mut star_dome_q: Query<&mut Transform, (With<StarDome>, Without<SunLight>, Without<SkySun>, Without<SkyMoon>)>,
    mut cam_q: Query<(&GlobalTransform, &mut DistanceFog), With<PlayerCamera>>,
) {
    let sun_dir = clock.sun_direction();
    let moon_dir = -sun_dir;
    let day_t = clock.daylight_factor();
    let golden_t = clock.golden_hour_factor();
    let cloud = weather.cloudiness;

    // Sky color palette: deep starry night -> warm golden horizon -> crisp natural blue day -> misty overcast
    let night_sky = Vec3::new(0.05, 0.08, 0.15);
    let golden_sky = Vec3::new(0.86, 0.56, 0.38);
    let day_sky = Vec3::new(0.64, 0.80, 0.91);
    let overcast_sky = Vec3::new(0.46, 0.51, 0.55) * (0.28 + day_t * 0.72);

    let clear_rgb = night_sky.lerp(day_sky, day_t).lerp(golden_sky, golden_t * 0.58 * (1.0 - cloud));
    let sky_rgb = clear_rgb.lerp(overcast_sky, cloud * 0.75);
    clear_color.0 = Color::srgb(sky_rgb.x, sky_rgb.y, sky_rgb.z);

    // Ambient light
    let night_amb = Vec3::new(0.28, 0.36, 0.52);
    let day_amb = Vec3::new(0.86, 0.91, 0.96);
    let amb_rgb = night_amb.lerp(day_amb, day_t);
    ambient.color = Color::srgb(amb_rgb.x, amb_rgb.y, amb_rgb.z);
    ambient.brightness = (90.0 + day_t * 320.0) * (1.0 - cloud * 0.28);

    // Directional light smoothly switches between Sun (day) and Moon (night)
    if let Ok((mut light, mut transform)) = sun_light_q.get_single_mut() {
        let is_day = sun_dir.y >= -0.04;
        let active_dir = if is_day { sun_dir } else { moon_dir };
        *transform = Transform::from_translation(active_dir * 80.0).looking_at(Vec3::ZERO, Vec3::Y);

        if is_day {
            let sun_day_col = Vec3::new(1.0, 0.96, 0.89);
            let sun_gold_col = Vec3::new(1.0, 0.72, 0.44);
            let tint = clock.season().light_tint();
            let c = (sun_day_col.lerp(sun_gold_col, golden_t * 0.8) * tint).clamp(Vec3::ZERO, Vec3::ONE);
            light.color = Color::srgb(c.x, c.y, c.z);
            light.illuminance = ((1_800.0 + day_t * 15_500.0) * (1.0 - cloud * 0.52)).max(1_200.0);
        } else {
            light.color = Color::srgb(0.62, 0.74, 0.95);
            light.illuminance = 1_400.0 * moon_dir.y.clamp(0.15, 1.0) * (1.0 - cloud * 0.45);
        }
    }

    // Anchor sky bodies & fog to camera (fog closes in gently during rain/snow)
    let cam_pos = if let Ok((cam_gt, mut fog)) = cam_q.get_single_mut() {
        let fog_rgb = sky_rgb.lerp(Vec3::new(0.82, 0.86, 0.90), day_t * 0.25);
        fog.color = Color::srgba(fog_rgb.x, fog_rgb.y, fog_rgb.z, 1.0);
        fog.falloff = FogFalloff::Linear {
            start: 42.0 - cloud * 20.0,
            end: 82.0 - cloud * 26.0,
        };
        cam_gt.translation()
    } else {
        Vec3::ZERO
    };

    if let Ok(mut sun_t) = sun_disc_q.get_single_mut() {
        *sun_t = Transform::from_translation(cam_pos + sun_dir * SKY_BODY_DISTANCE)
            .looking_at(cam_pos, Vec3::Y);
    }

    if let Ok(mut moon_t) = moon_disc_q.get_single_mut() {
        *moon_t = Transform::from_translation(cam_pos + moon_dir * SKY_BODY_DISTANCE)
            .looking_at(cam_pos, Vec3::Y);
    }

    if let Ok(mut star_t) = star_dome_q.get_single_mut() {
        star_t.translation = cam_pos;
        star_t.rotation = Quat::from_rotation_z(clock.time_of_day * TAU);
    }

    // Fade stars in at night (hidden behind heavy clouds)
    let star_alpha = ((1.0 - day_t * 1.45) * (1.0 - cloud)).clamp(0.0, 0.92);
    if let Some(mat) = materials.get_mut(&star_mat.0) {
        mat.base_color = Color::srgba(0.95, 0.97, 1.0, star_alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daylight_peaks_at_noon_and_drops_at_midnight() {
        let noon = WorldClock {
            time_of_day: 0.5,
            ..default()
        };
        let midnight = WorldClock {
            time_of_day: 0.0,
            ..default()
        };
        assert!(noon.daylight_factor() > 0.95);
        assert!(midnight.daylight_factor() < 0.05);
    }
}
