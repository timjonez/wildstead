use bevy::prelude::*;
use rand::Rng;

use crate::player::controller::PlayerCamera;

use super::sky::{Season, WorldClock};
use super::weather::WeatherState;

const FIREFLY_COUNT: usize = 42;
const LEAF_COUNT: usize = 36;

#[derive(Component)]
pub struct Firefly {
    pub anchor_offset: Vec3,
    pub phase: f32,
}

#[derive(Component)]
pub struct FallingLeaf {
    pub offset: Vec3,
    pub speed: f32,
    pub sway_phase: f32,
}

#[derive(Resource)]
pub struct LeafMaterials {
    pub green: Handle<StandardMaterial>,
    pub autumn_gold: Handle<StandardMaterial>,
    pub autumn_russet: Handle<StandardMaterial>,
}

pub fn setup_ambient_particles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let firefly_mesh = meshes.add(Cuboid::new(0.08, 0.08, 0.08));
    let firefly_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.96, 0.45),
        emissive: LinearRgba::rgb(2.4, 2.5, 0.65),
        unlit: true,
        ..default()
    });

    let leaf_mesh = meshes.add(Cuboid::new(0.14, 0.03, 0.14));
    let green = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.52, 0.22),
        perceptual_roughness: 0.9,
        ..default()
    });
    let autumn_gold = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.58, 0.18),
        perceptual_roughness: 0.9,
        ..default()
    });
    let autumn_russet = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.30, 0.15),
        perceptual_roughness: 0.9,
        ..default()
    });

    commands.insert_resource(LeafMaterials {
        green: green.clone(),
        autumn_gold,
        autumn_russet,
    });

    let mut rng = rand::thread_rng();

    for _ in 0..FIREFLY_COUNT {
        let anchor_offset = Vec3::new(
            rng.gen_range(-20.0..20.0),
            rng.gen_range(-1.5..4.5),
            rng.gen_range(-20.0..20.0),
        );
        commands.spawn((
            Firefly {
                anchor_offset,
                phase: rng.gen_range(0.0..6.28),
            },
            Mesh3d(firefly_mesh.clone()),
            MeshMaterial3d(firefly_mat.clone()),
            Transform::from_translation(anchor_offset),
            Visibility::Hidden,
        ));
    }

    for _ in 0..LEAF_COUNT {
        let offset = Vec3::new(
            rng.gen_range(-18.0..18.0),
            rng.gen_range(-2.0..12.0),
            rng.gen_range(-18.0..18.0),
        );
        commands.spawn((
            FallingLeaf {
                offset,
                speed: rng.gen_range(0.75..1.45),
                sway_phase: rng.gen_range(0.0..6.28),
            },
            Mesh3d(leaf_mesh.clone()),
            MeshMaterial3d(green.clone()),
            Transform::from_translation(offset),
            Visibility::Hidden,
        ));
    }
}

pub fn animate_ambient_particles(
    time: Res<Time>,
    clock: Res<WorldClock>,
    weather: Res<WeatherState>,
    leaf_mats: Res<LeafMaterials>,
    cam_q: Query<&GlobalTransform, With<PlayerCamera>>,
    mut fireflies_q: Query<(&Firefly, &mut Transform, &mut Visibility), Without<FallingLeaf>>,
    mut leaves_q: Query<
        (
            &mut FallingLeaf,
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<Firefly>,
    >,
) {
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    let cam_pos = cam_q
        .get_single()
        .map(|gt| gt.translation())
        .unwrap_or(Vec3::ZERO);

    let season = clock.season();
    let day_t = clock.daylight_factor();

    // Fireflies emerge on mild dusk/night evenings (Spring, Summer, Autumn)
    let show_fireflies =
        day_t < 0.36 && season != Season::Winter && !weather.current.is_precipitating();
    for (ff, mut tr, mut vis) in &mut fireflies_q {
        if !show_fireflies {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        let drift = Vec3::new(
            (t * 0.7 + ff.phase).sin() * 1.4,
            (t * 1.3 + ff.phase * 1.9).cos() * 0.55,
            (t * 0.6 + ff.phase * 0.8).cos() * 1.4,
        );
        tr.translation = cam_pos + ff.anchor_offset + drift;
        let pulse = 0.55 + 0.55 * (t * 3.2 + ff.phase * 2.1).sin().abs();
        tr.scale = Vec3::splat(pulse);
    }

    // Falling leaves flutter down gently during daytime (especially rich in Autumn)
    let show_leaves = day_t > 0.25 && season != Season::Winter;
    let mut rng = rand::thread_rng();
    for (mut leaf, mut tr, mut vis, mut mat) in &mut leaves_q {
        if !show_leaves {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;

        let desired_mat = match season {
            Season::Autumn => {
                if (leaf.sway_phase as u32) % 2 == 0 {
                    &leaf_mats.autumn_gold
                } else {
                    &leaf_mats.autumn_russet
                }
            }
            _ => &leaf_mats.green,
        };
        if mat.0 != *desired_mat {
            mat.0 = desired_mat.clone();
        }

        leaf.offset.y -= leaf.speed * dt;
        leaf.offset.x += (t * 1.6 + leaf.sway_phase).sin() * 0.85 * dt;
        leaf.offset.z += (t * 1.2 + leaf.sway_phase).cos() * 0.65 * dt;

        if leaf.offset.y < -3.0 {
            leaf.offset.x = rng.gen_range(-18.0..18.0);
            leaf.offset.y = rng.gen_range(8.0..13.0);
            leaf.offset.z = rng.gen_range(-18.0..18.0);
        }

        tr.translation = cam_pos + leaf.offset;
        tr.rotation = Quat::from_euler(
            EulerRot::XYZ,
            (t * 2.1 + leaf.sway_phase).sin() * 0.6,
            t * 1.2 + leaf.sway_phase,
            (t * 1.8 + leaf.sway_phase).cos() * 0.6,
        );
    }
}
