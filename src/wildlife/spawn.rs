use bevy::prelude::*;
use rand::Rng;

use crate::player::controller::Player;
use crate::world::block::BlockType;
use crate::world::chunk::world_to_chunk;
use crate::world::gen::SEA_LEVEL;
use crate::world::VoxelWorld;

use super::model::{spawn_animal_entity, WildlifeAssets};
use super::{Animal, AnimalSpecies};

const MAX_DEER: usize = 9;
const MAX_RABBITS: usize = 10;
const MAX_FOXES: usize = 5;
const MAX_DUCKS: usize = 8;
const MAX_SONGBIRDS: usize = 12;
const MAX_FISH: usize = 12;
const MAX_CHICKENS: usize = 7;
const MAX_BEARS: usize = 3;

const SPAWN_MIN_DIST: f32 = 16.0;
const SPAWN_MAX_DIST: f32 = 54.0;
const DESPAWN_DIST: f32 = 76.0;

#[derive(Resource)]
pub struct WildlifeSpawnTimer {
    pub timer: Timer,
    pub next_herd_id: u32,
}

impl Default for WildlifeSpawnTimer {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(0.85, TimerMode::Repeating),
            next_herd_id: 1,
        }
    }
}

pub fn spawn_wildlife_around_player(
    mut commands: Commands,
    time: Res<Time>,
    mut spawner: ResMut<WildlifeSpawnTimer>,
    world: Res<VoxelWorld>,
    assets: Res<WildlifeAssets>,
    player_q: Query<&Transform, With<Player>>,
    animals_q: Query<&Animal>,
) {
    if !spawner.timer.tick(time.delta()).just_finished() {
        return;
    }

    let Ok(player_t) = player_q.get_single() else {
        return;
    };
    let player_pos = player_t.translation;

    let mut deer = 0;
    let mut rabbits = 0;
    let mut foxes = 0;
    let mut ducks = 0;
    let mut birds = 0;
    let mut fish = 0;
    let mut chickens = 0;
    let mut bears = 0;
    for a in &animals_q {
        match a.species {
            AnimalSpecies::Deer => deer += 1,
            AnimalSpecies::Rabbit => rabbits += 1,
            AnimalSpecies::Fox => foxes += 1,
            AnimalSpecies::Duck => ducks += 1,
            AnimalSpecies::Songbird => birds += 1,
            AnimalSpecies::Fish => fish += 1,
            AnimalSpecies::Chicken => chickens += 1,
            AnimalSpecies::Bear => bears += 1,
        }
    }

    let mut rng = rand::thread_rng();

    // Try a few candidate positions per tick
    for _ in 0..4 {
        let angle = rng.gen_range(0.0..std::f32::consts::TAU);
        let dist = rng.gen_range(SPAWN_MIN_DIST..SPAWN_MAX_DIST);
        let wx = (player_pos.x + angle.cos() * dist).floor() as i32;
        let wz = (player_pos.z + angle.sin() * dist).floor() as i32;

        // Songbirds spawn in the sky above loaded terrain
        if birds < MAX_SONGBIRDS && rng.gen_bool(0.32) {
            let ground_y = world.generator.terrain_height_at(wx, wz).max(SEA_LEVEL);
            let (cpos, _) = world_to_chunk(IVec3::new(wx, ground_y, wz));
            if world.is_chunk_loaded(cpos) {
                let sky_y = ground_y as f32 + rng.gen_range(10.0..18.0);
                spawn_animal_entity(
                    &mut commands,
                    &assets,
                    AnimalSpecies::Songbird,
                    Vec3::new(wx as f32 + 0.5, sky_y, wz as f32 + 0.5),
                    0,
                    &mut rng,
                );
                birds += 1;
                continue;
            }
        }

        let Some((surface_y, surface_block)) = find_surface(&world, wx, wz) else {
            continue;
        };

        // Ducks on water & Fish beneath the surface
        if surface_block == BlockType::Water {
            if fish < MAX_FISH && world.get_block(IVec3::new(wx, surface_y - 1, wz)).is_liquid() && rng.gen_bool(0.55) {
                let spawn_pos = Vec3::new(wx as f32 + 0.5, surface_y as f32 - 0.55, wz as f32 + 0.5);
                spawn_animal_entity(&mut commands, &assets, AnimalSpecies::Fish, spawn_pos, 0, &mut rng);
                fish += 1;
                continue;
            }
            if ducks < MAX_DUCKS {
                let spawn_pos = Vec3::new(wx as f32 + 0.5, surface_y as f32 + 0.80, wz as f32 + 0.5);
                spawn_animal_entity(&mut commands, &assets, AnimalSpecies::Duck, spawn_pos, 0, &mut rng);
                ducks += 1;
                continue;
            }
        }

        // Land wildlife on grass or dirt
        if matches!(surface_block, BlockType::Grass | BlockType::Dirt) {
            let base_pos = Vec3::new(wx as f32 + 0.5, surface_y as f32 + 1.0, wz as f32 + 0.5);

            if bears < MAX_BEARS && surface_y >= 31 && rng.gen_bool(0.18) {
                spawn_animal_entity(&mut commands, &assets, AnimalSpecies::Bear, base_pos, 0, &mut rng);
                bears += 1;
            } else if deer < MAX_DEER && rng.gen_bool(0.32) {
                let herd_id = spawner.next_herd_id;
                spawner.next_herd_id += 1;
                let herd_size = rng.gen_range(2..=3).min(MAX_DEER - deer);
                for i in 0..herd_size {
                    let ox = if i == 0 { 0 } else { rng.gen_range(-3..=3) };
                    let oz = if i == 0 { 0 } else { rng.gen_range(-3..=3) };
                    if let Some((sy, sb)) = find_surface(&world, wx + ox, wz + oz) {
                        if matches!(sb, BlockType::Grass | BlockType::Dirt) {
                            let p = Vec3::new((wx + ox) as f32 + 0.5, sy as f32 + 1.0, (wz + oz) as f32 + 0.5);
                            spawn_animal_entity(&mut commands, &assets, AnimalSpecies::Deer, p, herd_id, &mut rng);
                            deer += 1;
                        }
                    }
                }
            } else if chickens < MAX_CHICKENS && rng.gen_bool(0.35) {
                spawn_animal_entity(&mut commands, &assets, AnimalSpecies::Chicken, base_pos, 0, &mut rng);
                chickens += 1;
            } else if rabbits < MAX_RABBITS && rng.gen_bool(0.55) {
                spawn_animal_entity(&mut commands, &assets, AnimalSpecies::Rabbit, base_pos, 0, &mut rng);
                rabbits += 1;
            } else if foxes < MAX_FOXES {
                spawn_animal_entity(&mut commands, &assets, AnimalSpecies::Fox, base_pos, 0, &mut rng);
                foxes += 1;
            }
        }
    }
}

pub fn despawn_far_wildlife(
    mut commands: Commands,
    player_q: Query<&Transform, With<Player>>,
    animals_q: Query<(Entity, &Transform), With<Animal>>,
) {
    let Ok(player_t) = player_q.get_single() else {
        return;
    };
    let p = player_t.translation;
    let max_dist_sq = DESPAWN_DIST * DESPAWN_DIST;

    for (entity, t) in &animals_q {
        let dx = t.translation.x - p.x;
        let dz = t.translation.z - p.z;
        if dx * dx + dz * dz > max_dist_sq {
            commands.entity(entity).despawn_recursive();
        }
    }
}

/// Scans downward from above terrain height to find an open surface voxel with air clearance.
fn find_surface(world: &VoxelWorld, wx: i32, wz: i32) -> Option<(i32, BlockType)> {
    let approx = world.generator.terrain_height_at(wx, wz).max(SEA_LEVEL);
    let (cpos, _) = world_to_chunk(IVec3::new(wx, approx, wz));
    if !world.is_chunk_loaded(cpos) {
        return None;
    }

    for y in (approx - 4..=approx + 4).rev() {
        let block = world.get_block(IVec3::new(wx, y, wz));
        let above1 = world.get_block(IVec3::new(wx, y + 1, wz));
        let above2 = world.get_block(IVec3::new(wx, y + 2, wz));
        if (block.is_solid() || block.is_liquid()) && above1 == BlockType::Air && above2 == BlockType::Air {
            return Some((y, block));
        }
    }
    None
}
