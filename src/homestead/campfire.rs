use std::collections::HashMap;

use bevy::prelude::*;
use rand::Rng;

use crate::atmosphere::sky::WorldClock;
use crate::player::controller::Player;
use crate::world::block::BlockType;

use super::crafting::{CozyToast, CraftingMenuState};
use super::inventory::Inventory;

#[derive(Resource)]
pub struct HomesteadStats {
    pub hunger: f32,
    pub warmth: f32,
    pub cozy: bool,
    pub home_spawn: Option<Vec3>,
}

impl Default for HomesteadStats {
    fn default() -> Self {
        Self {
            hunger: 100.0,
            warmth: 85.0,
            cozy: true,
            home_spawn: None,
        }
    }
}

#[derive(Resource, Default)]
pub struct PlacedLightSources {
    pub sources: HashMap<IVec3, (Entity, BlockType)>,
}

#[derive(Component)]
pub struct FlickerLight {
    pub base_intensity: f32,
    pub phase: f32,
    pub is_fire: bool,
}

#[derive(Component)]
pub struct SmokeParticle {
    pub age: f32,
    pub lifetime: f32,
    pub drift: Vec3,
}

#[derive(Resource)]
pub struct SmokeAssets {
    pub mesh: Handle<Mesh>,
    pub material: Handle<StandardMaterial>,
    pub spawn_timer: Timer,
}

pub fn setup_smoke_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Cuboid::new(0.24, 0.24, 0.24));
    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.82, 0.80, 0.78, 0.45),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.insert_resource(SmokeAssets {
        mesh,
        material,
        spawn_timer: Timer::from_seconds(0.32, TimerMode::Repeating),
    });
}

/// Registers a warm light entity when placing a Campfire or Lantern.
pub fn register_placed_light(
    commands: &mut Commands,
    lights: &mut PlacedLightSources,
    pos: IVec3,
    block: BlockType,
) {
    if !matches!(block, BlockType::Campfire | BlockType::Lantern) {
        return;
    }
    if let Some((old, _)) = lights.sources.remove(&pos) {
        commands.entity(old).despawn_recursive();
    }

    let (color, intensity, range, is_fire) = match block {
        BlockType::Campfire => (Color::srgb(1.0, 0.62, 0.26), 140_000.0, 16.0, true),
        BlockType::Lantern => (Color::srgb(1.0, 0.84, 0.50), 95_000.0, 13.0, false),
        _ => return,
    };

    let entity = commands
        .spawn((
            FlickerLight {
                base_intensity: intensity,
                phase: (pos.x as f32 * 1.7 + pos.z as f32 * 2.3),
                is_fire,
            },
            PointLight {
                color,
                intensity,
                range,
                shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(pos.as_vec3() + Vec3::new(0.5, 0.9, 0.5)),
        ))
        .id();

    lights.sources.insert(pos, (entity, block));
}

/// Removes a registered light entity if a Campfire or Lantern is broken.
pub fn unregister_placed_light(
    commands: &mut Commands,
    lights: &mut PlacedLightSources,
    pos: IVec3,
) {
    if let Some((entity, _)) = lights.sources.remove(&pos) {
        commands.entity(entity).despawn_recursive();
    }
}

pub fn animate_placed_lights_and_smoke(
    mut commands: Commands,
    time: Res<Time>,
    lights: Res<PlacedLightSources>,
    mut smoke_assets: ResMut<SmokeAssets>,
    mut light_q: Query<(&FlickerLight, &mut PointLight)>,
    mut smoke_q: Query<(Entity, &mut SmokeParticle, &mut Transform)>,
) {
    let elapsed = time.elapsed_secs();
    let dt = time.delta_secs().min(0.05);

    for (flicker, mut point_light) in &mut light_q {
        if flicker.is_fire {
            let wave = (elapsed * 7.5 + flicker.phase).sin() * 0.08
                + (elapsed * 13.2 + flicker.phase * 1.7).cos() * 0.05;
            point_light.intensity = flicker.base_intensity * (1.0 + wave);
        }
    }

    // Spawn rising smoke puffs from campfires
    if smoke_assets.spawn_timer.tick(time.delta()).just_finished() {
        let mut rng = rand::thread_rng();
        for (&pos, &(_, kind)) in &lights.sources {
            if kind == BlockType::Campfire {
                let jitter = Vec3::new(rng.gen_range(-0.18..0.18), 0.95, rng.gen_range(-0.18..0.18));
                let drift = Vec3::new(rng.gen_range(-0.22..0.22), rng.gen_range(0.75..1.15), rng.gen_range(-0.22..0.22));
                commands.spawn((
                    SmokeParticle {
                        age: 0.0,
                        lifetime: rng.gen_range(2.2..3.6),
                        drift,
                    },
                    Mesh3d(smoke_assets.mesh.clone()),
                    MeshMaterial3d(smoke_assets.material.clone()),
                    Transform::from_translation(pos.as_vec3() + Vec3::new(0.5, 0.0, 0.5) + jitter),
                ));
            }
        }
    }

    // Drift & scale existing smoke puffs
    for (entity, mut smoke, mut transform) in &mut smoke_q {
        smoke.age += dt;
        if smoke.age >= smoke.lifetime {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation += smoke.drift * dt;
        let t = smoke.age / smoke.lifetime;
        let scale = (0.7 + t * 1.6) * (1.0 - t * 0.55);
        transform.scale = Vec3::splat(scale.max(0.05));
    }
}

pub fn update_homestead_stats(
    time: Res<Time>,
    clock: Res<WorldClock>,
    lights: Res<PlacedLightSources>,
    player_q: Query<(&Transform, &Player)>,
    mut stats: ResMut<HomesteadStats>,
    mut crafting: ResMut<CraftingMenuState>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((player_t, player)) = player_q.get_single() else {
        return;
    };
    let pos = player_t.translation;

    // Check campfire / lantern proximity
    let mut near_campfire = false;
    let mut near_lantern = false;
    for (&lpos, &(_, kind)) in &lights.sources {
        let dist_sq = (lpos.as_vec3() + Vec3::splat(0.5)).distance_squared(pos);
        if kind == BlockType::Campfire && dist_sq <= 6.5 * 6.5 {
            near_campfire = true;
        } else if kind == BlockType::Lantern && dist_sq <= 5.0 * 5.0 {
            near_lantern = true;
        }
    }
    crafting.near_campfire = near_campfire;

    // Very gentle hunger drain
    let speed = Vec2::new(player.velocity.x, player.velocity.z).length();
    let drain = if speed > 5.5 {
        0.24
    } else if speed > 0.3 {
        0.13
    } else {
        0.04
    };
    stats.hunger = (stats.hunger - drain * dt).clamp(0.0, 100.0);

    // Warmth responds gently to sun & campfires
    let target_warmth = if near_campfire {
        100.0
    } else if near_lantern {
        82.0
    } else {
        50.0 + clock.daylight_factor() * 34.0
    };
    let warmth_rate = if near_campfire { 8.0 } else { 1.4 };
    stats.warmth = stats.warmth.lerp(target_warmth, (warmth_rate * dt).min(1.0));
    stats.cozy = near_campfire || (stats.hunger >= 60.0 && stats.warmth >= 70.0);
}

pub fn handle_eat_shortcut(
    keys: Res<ButtonInput<KeyCode>>,
    crafting: Res<CraftingMenuState>,
    mut inventory: ResMut<Inventory>,
    mut stats: ResMut<HomesteadStats>,
    mut toast: ResMut<CozyToast>,
) {
    if crafting.open || !keys.just_pressed(KeyCode::KeyF) {
        return;
    }
    if let Some((name, hunger, warmth)) = inventory.eat_best_food() {
        stats.hunger = (stats.hunger + hunger).min(100.0);
        stats.warmth = (stats.warmth + warmth).min(100.0);
        toast.show(format!("Ate {name}"));
    } else {
        toast.show("No food in pack — forage berry bushes!");
    }
}

pub fn tick_cozy_toast(time: Res<Time>, mut toast: ResMut<CozyToast>) {
    if toast.timer > 0.0 {
        toast.timer -= time.delta_secs();
        if toast.timer <= 0.0 {
            toast.message = None;
        }
    }
}
