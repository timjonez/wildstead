use bevy::prelude::*;
use rand::Rng;

use crate::homestead::crafting::{CozyToast, CraftingMenuState};
use crate::player::controller::PlayerCamera;
use crate::world::gen::SNOW_LINE;

const PRECIP_POOL_SIZE: usize = 120;
const PRECIP_RADIUS: f32 = 20.0;
const PRECIP_HEIGHT: f32 = 16.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeatherKind {
    Clear,
    Overcast,
    Rain,
    Snow,
}

impl WeatherKind {
    pub const fn display_name(self) -> &'static str {
        match self {
            WeatherKind::Clear => "Clear",
            WeatherKind::Overcast => "Overcast",
            WeatherKind::Rain => "Rain",
            WeatherKind::Snow => "Snow",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            WeatherKind::Clear => WeatherKind::Overcast,
            WeatherKind::Overcast => WeatherKind::Rain,
            WeatherKind::Rain => WeatherKind::Snow,
            WeatherKind::Snow => WeatherKind::Clear,
        }
    }

    pub const fn as_u8(self) -> u8 {
        match self {
            WeatherKind::Clear => 0,
            WeatherKind::Overcast => 1,
            WeatherKind::Rain => 2,
            WeatherKind::Snow => 3,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => WeatherKind::Overcast,
            2 => WeatherKind::Rain,
            3 => WeatherKind::Snow,
            _ => WeatherKind::Clear,
        }
    }

    pub const fn is_precipitating(self) -> bool {
        matches!(self, WeatherKind::Rain | WeatherKind::Snow)
    }

    pub const fn cloud_cover(self) -> f32 {
        match self {
            WeatherKind::Clear => 0.0,
            WeatherKind::Overcast => 0.55,
            WeatherKind::Rain => 0.85,
            WeatherKind::Snow => 0.78,
        }
    }
}

#[derive(Resource)]
pub struct WeatherState {
    pub current: WeatherKind,
    pub cloudiness: f32,
    pub change_timer: f32,
}

impl Default for WeatherState {
    fn default() -> Self {
        Self {
            current: WeatherKind::Clear,
            cloudiness: 0.0,
            change_timer: 210.0,
        }
    }
}

#[derive(Component)]
pub struct PrecipParticle {
    pub offset: Vec3,
    pub speed_mult: f32,
}

#[derive(Resource)]
pub struct WeatherMaterials {
    pub rain: Handle<StandardMaterial>,
    pub snow: Handle<StandardMaterial>,
}

pub fn setup_weather_particles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let rain = materials.add(StandardMaterial {
        base_color: Color::srgba(0.72, 0.82, 0.92, 0.55),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let snow = materials.add(StandardMaterial {
        base_color: Color::srgba(0.95, 0.97, 1.0, 0.85),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.insert_resource(WeatherMaterials {
        rain: rain.clone(),
        snow,
    });

    let mut rng = rand::thread_rng();
    for _ in 0..PRECIP_POOL_SIZE {
        let offset = Vec3::new(
            rng.gen_range(-PRECIP_RADIUS..PRECIP_RADIUS),
            rng.gen_range(-4.0..PRECIP_HEIGHT),
            rng.gen_range(-PRECIP_RADIUS..PRECIP_RADIUS),
        );
        commands.spawn((
            PrecipParticle {
                offset,
                speed_mult: rng.gen_range(0.85..1.20),
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(rain.clone()),
            Transform::from_translation(offset).with_scale(Vec3::new(0.03, 0.55, 0.03)),
            Visibility::Hidden,
        ));
    }
}

pub fn update_weather(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    crafting: Res<CraftingMenuState>,
    mut weather: ResMut<WeatherState>,
    mut toast: ResMut<CozyToast>,
) {
    let dt = time.delta_secs().min(0.05);

    if !crafting.open && keys.just_pressed(KeyCode::KeyG) {
        weather.current = weather.current.next();
        weather.change_timer = 210.0;
        toast.show(format!("Weather: {}", weather.current.display_name()));
    } else {
        weather.change_timer -= dt;
        if weather.change_timer <= 0.0 {
            let mut rng = rand::thread_rng();
            let roll: f32 = rng.gen();
            weather.current = if roll < 0.48 {
                WeatherKind::Clear
            } else if roll < 0.72 {
                WeatherKind::Overcast
            } else if roll < 0.92 {
                WeatherKind::Rain
            } else {
                WeatherKind::Snow
            };
            weather.change_timer = rng.gen_range(160.0..300.0);
        }
    }

    let target_cloud = weather.current.cloud_cover();
    weather.cloudiness = weather.cloudiness.lerp(target_cloud, (0.45 * dt).min(1.0));
}

pub fn animate_weather_particles(
    time: Res<Time>,
    weather: Res<WeatherState>,
    mats: Res<WeatherMaterials>,
    cam_q: Query<&GlobalTransform, With<PlayerCamera>>,
    mut drops_q: Query<(
        &mut PrecipParticle,
        &mut Transform,
        &mut Visibility,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let dt = time.delta_secs().min(0.05);
    let cam_pos = cam_q
        .get_single()
        .map(|gt| gt.translation())
        .unwrap_or(Vec3::ZERO);

    let active = weather.current.is_precipitating();
    let is_snow = weather.current == WeatherKind::Snow || cam_pos.y >= SNOW_LINE as f32;
    let fall_speed = if is_snow { 2.4 } else { 15.5 };
    let scale = if is_snow {
        Vec3::new(0.11, 0.11, 0.11)
    } else {
        Vec3::new(0.03, 0.58, 0.03)
    };
    let target_mat = if is_snow { &mats.snow } else { &mats.rain };

    let mut rng = rand::thread_rng();

    for (mut p, mut t, mut vis, mut mat) in &mut drops_q {
        if !active {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        if mat.0 != *target_mat {
            mat.0 = target_mat.clone();
        }

        p.offset.y -= fall_speed * p.speed_mult * dt;
        if is_snow {
            p.offset.x += (time.elapsed_secs() * 1.4 + p.speed_mult * 5.0).sin() * 0.7 * dt;
        }

        if p.offset.y < -5.0 {
            p.offset.x = rng.gen_range(-PRECIP_RADIUS..PRECIP_RADIUS);
            p.offset.y = rng.gen_range(PRECIP_HEIGHT * 0.65..PRECIP_HEIGHT);
            p.offset.z = rng.gen_range(-PRECIP_RADIUS..PRECIP_RADIUS);
        }

        t.translation = cam_pos + p.offset;
        t.scale = scale;
    }
}
