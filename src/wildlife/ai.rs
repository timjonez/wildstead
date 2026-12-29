use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use rand::Rng;

use crate::player::controller::Player;
use crate::world::chunk::world_to_chunk;
use crate::world::gen::SEA_LEVEL;
use crate::world::VoxelWorld;

use super::{Animal, AnimalSpecies, AnimalState};

const ANIMAL_GRAVITY: f32 = 22.0;

pub fn update_wildlife_ai(
    time: Res<Time>,
    world: Res<VoxelWorld>,
    player_q: Query<(&Transform, &Player), Without<Animal>>,
    mut animals_q: Query<(Entity, &mut Animal, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.05);
    let mut rng = rand::thread_rng();

    let (player_pos, player_noise_mult) = player_q
        .get_single()
        .map(|(t, p)| {
            let speed = Vec2::new(p.velocity.x, p.velocity.z).length();
            let mult = if p.crouching {
                0.55
            } else if speed > 5.5 {
                1.45
            } else {
                1.0
            };
            (t.translation, mult)
        })
        .unwrap_or((Vec3::splat(9999.0), 1.0));

    // Snapshot deer positions & flee states for lightweight herd cohesion and alarm propagation.
    let deer_snapshot: Vec<(Entity, u32, Vec3, bool)> = animals_q
        .iter()
        .filter(|(_, a, _)| a.species == AnimalSpecies::Deer)
        .map(|(e, a, t)| (e, a.herd_id, t.translation, a.state == AnimalState::Flee))
        .collect();

    for (entity, mut animal, mut transform) in &mut animals_q {
        let pos = transform.translation;
        let to_player = pos - player_pos;
        let horiz_dist_to_player = Vec2::new(to_player.x, to_player.z).length();
        let spook_radius = animal.species.spook_radius() * player_noise_mult;

        match animal.species {
            AnimalSpecies::Songbird => {
                update_songbird(&mut animal, &mut transform, &world, dt, &mut rng);
                continue;
            }
            AnimalSpecies::Duck => {
                update_duck(
                    &mut animal,
                    &mut transform,
                    &world,
                    player_pos,
                    horiz_dist_to_player,
                    spook_radius,
                    dt,
                    &mut rng,
                );
                continue;
            }
            AnimalSpecies::Fish => {
                update_fish(
                    &mut animal,
                    &mut transform,
                    &world,
                    player_pos,
                    horiz_dist_to_player,
                    spook_radius,
                    dt,
                    &mut rng,
                );
                continue;
            }
            _ => {}
        }

        // Wait for chunk under land animal to be loaded.
        let (chunk_pos, _) = world_to_chunk(pos.floor().as_ivec3());
        if !world.is_chunk_loaded(chunk_pos) {
            continue;
        }

        // Check spook from player or startled deer herd mate
        let herd_alarm = animal.species == AnimalSpecies::Deer
            && deer_snapshot.iter().any(|(other_e, herd, other_pos, fleeing)| {
                *other_e != entity
                    && *herd == animal.herd_id
                    && *fleeing
                    && other_pos.distance_squared(pos) < 18.0 * 18.0
            });

        if horiz_dist_to_player < spook_radius || herd_alarm {
            animal.state = AnimalState::Flee;
            animal.state_timer = rng.gen_range(2.6..4.5);
            let away = Vec2::new(to_player.x, to_player.z).normalize_or_zero();
            if away != Vec2::ZERO {
                animal.target_yaw = (-away.x).atan2(-away.y) + rng.gen_range(-0.35..0.35);
            }
        }

        // State timer transitions
        animal.state_timer -= dt;
        if animal.state_timer <= 0.0 {
            match animal.state {
                AnimalState::Flee => {
                    if horiz_dist_to_player > spook_radius * 1.4 {
                        animal.state = AnimalState::Idle;
                        animal.state_timer = rng.gen_range(2.0..4.5);
                    } else {
                        animal.state_timer = 1.5;
                    }
                }
                AnimalState::Idle | AnimalState::Graze => {
                    animal.state = AnimalState::Wander;
                    animal.state_timer = rng.gen_range(3.0..7.0);

                    // Deer drift softly back toward their herd center if strayed.
                    let mut chosen_yaw = animal.yaw + rng.gen_range(-1.8..1.8);
                    if animal.species == AnimalSpecies::Deer {
                        let mut sum = Vec3::ZERO;
                        let mut count = 0;
                        for (other_e, herd, other_pos, _) in &deer_snapshot {
                            if *other_e != entity && *herd == animal.herd_id {
                                sum += *other_pos;
                                count += 1;
                            }
                        }
                        if count > 0 {
                            let center = sum / count as f32;
                            let to_herd = center - pos;
                            if Vec2::new(to_herd.x, to_herd.z).length() > 9.0 {
                                chosen_yaw =
                                    (-to_herd.x).atan2(-to_herd.z) + rng.gen_range(-0.4..0.4);
                            }
                        }
                    }
                    animal.target_yaw = chosen_yaw;
                }
                AnimalState::Wander => {
                    let graze_chance = match animal.species {
                        AnimalSpecies::Deer => 0.58,
                        AnimalSpecies::Rabbit => 0.45,
                        AnimalSpecies::Chicken => 0.65,
                        AnimalSpecies::Bear => 0.35,
                        AnimalSpecies::Fox => 0.15,
                        _ => 0.0,
                    };
                    if rng.gen_bool(graze_chance) {
                        animal.state = AnimalState::Graze;
                        animal.state_timer = rng.gen_range(3.0..6.5);
                    } else {
                        animal.state = AnimalState::Idle;
                        animal.state_timer = rng.gen_range(1.8..4.2);
                    }
                }
                AnimalState::Swim | AnimalState::Fly => {}
            }
        }

        // Smoothly steer toward target yaw
        let turn_rate = if animal.state == AnimalState::Flee { 9.0 } else { 4.2 };
        animal.yaw = lerp_angle(animal.yaw, animal.target_yaw, (turn_rate * dt).min(1.0));
        transform.rotation = Quat::from_rotation_y(animal.yaw);

        let desired_speed = match animal.state {
            AnimalState::Wander => animal.species.walk_speed(),
            AnimalState::Flee => animal.species.flee_speed(),
            _ => 0.0,
        };

        let forward = Vec3::new(-animal.yaw.sin(), 0.0, -animal.yaw.cos());
        let mut next_horiz = forward * desired_speed;

        // Avoid stepping into water
        if desired_speed > 0.1 {
            let probe = (pos + forward * 1.1).floor().as_ivec3();
            let ahead_feet = world.get_block(probe);
            let ahead_below = world.get_block(probe - IVec3::Y);
            if ahead_feet.is_liquid() || ahead_below.is_liquid() {
                animal.target_yaw = animal.yaw + rng.gen_range(1.6..3.2);
                next_horiz = Vec3::ZERO;
            }
        }

        animal.velocity.x = animal.velocity.x.lerp(next_horiz.x, (10.0 * dt).min(1.0));
        animal.velocity.z = animal.velocity.z.lerp(next_horiz.z, (10.0 * dt).min(1.0));
        animal.velocity.y = (animal.velocity.y - ANIMAL_GRAVITY * dt).max(-28.0);

        // Move with lightweight voxel collision + 1-block step-up
        let hw = animal.species.half_width();
        let h = animal.species.height();
        let mut new_pos = pos;

        let try_horiz = Vec3::new(
            new_pos.x + animal.velocity.x * dt,
            new_pos.y,
            new_pos.z + animal.velocity.z * dt,
        );
        if !animal_collides(&world, try_horiz, hw, h) {
            new_pos.x = try_horiz.x;
            new_pos.z = try_horiz.z;
        } else {
            // Try stepping up 1 block
            let stepped = Vec3::new(try_horiz.x, new_pos.y + 1.02, try_horiz.z);
            if animal.grounded && !animal_collides(&world, stepped, hw, h) {
                new_pos = stepped;
            } else {
                // Blocked by a wall/tree: steer away
                animal.target_yaw = animal.yaw + rng.gen_range(1.2..2.8);
                animal.velocity.x = 0.0;
                animal.velocity.z = 0.0;
            }
        }

        // Vertical resolution
        let try_y = Vec3::new(new_pos.x, new_pos.y + animal.velocity.y * dt, new_pos.z);
        if !animal_collides(&world, try_y, hw, h) {
            new_pos.y = try_y.y;
            animal.grounded = false;
        } else {
            if animal.velocity.y < 0.0 {
                animal.grounded = true;
                new_pos.y = try_y.y.floor() + 1.0;
                if animal_collides(&world, new_pos, hw, h) {
                    new_pos.y = pos.y;
                }
            }
            animal.velocity.y = 0.0;
        }

        transform.translation = new_pos;
    }
}

#[allow(clippy::too_many_arguments)]
fn update_duck(
    animal: &mut Animal,
    transform: &mut Transform,
    world: &VoxelWorld,
    player_pos: Vec3,
    horiz_dist_to_player: f32,
    spook_radius: f32,
    dt: f32,
    rng: &mut impl Rng,
) {
    let pos = transform.translation;
    animal.state_timer -= dt;

    if horiz_dist_to_player < spook_radius {
        animal.state = AnimalState::Flee;
        animal.state_timer = 2.5;
        let away = Vec2::new(pos.x - player_pos.x, pos.z - player_pos.z).normalize_or_zero();
        if away != Vec2::ZERO {
            animal.target_yaw = (-away.x).atan2(-away.y);
        }
    } else if animal.state_timer <= 0.0 {
        animal.state = AnimalState::Swim;
        animal.state_timer = rng.gen_range(2.5..6.0);
        animal.target_yaw = animal.yaw + rng.gen_range(-1.5..1.5);
    }

    animal.yaw = lerp_angle(animal.yaw, animal.target_yaw, (3.5 * dt).min(1.0));
    transform.rotation = Quat::from_rotation_y(animal.yaw);

    let speed = if animal.state == AnimalState::Flee {
        animal.species.flee_speed()
    } else {
        animal.species.walk_speed()
    };

    let forward = Vec3::new(-animal.yaw.sin(), 0.0, -animal.yaw.cos());
    let next_xz = pos + forward * speed * dt;
    let probe_voxel = IVec3::new(next_xz.x.floor() as i32, SEA_LEVEL, next_xz.z.floor() as i32);

    if world.get_block(probe_voxel).is_liquid()
        && !world.get_block(probe_voxel + IVec3::Y).is_solid()
    {
        transform.translation.x = next_xz.x;
        transform.translation.z = next_xz.z;
        animal.velocity.x = forward.x * speed;
        animal.velocity.z = forward.z * speed;
    } else {
        // Turn gently back toward open water
        animal.target_yaw = animal.yaw + rng.gen_range(1.6..2.8);
        animal.velocity.x = 0.0;
        animal.velocity.z = 0.0;
    }

    // Float smoothly at water surface
    let water_y = SEA_LEVEL as f32 + 0.80;
    transform.translation.y = transform.translation.y.lerp(water_y, (6.0 * dt).min(1.0));
}

#[allow(clippy::too_many_arguments)]
fn update_fish(
    animal: &mut Animal,
    transform: &mut Transform,
    world: &VoxelWorld,
    player_pos: Vec3,
    horiz_dist_to_player: f32,
    spook_radius: f32,
    dt: f32,
    rng: &mut impl Rng,
) {
    let pos = transform.translation;
    animal.state_timer -= dt;

    if horiz_dist_to_player < spook_radius {
        animal.state = AnimalState::Flee;
        animal.state_timer = 2.0;
        let away = Vec2::new(pos.x - player_pos.x, pos.z - player_pos.z).normalize_or_zero();
        if away != Vec2::ZERO {
            animal.target_yaw = (-away.x).atan2(-away.y);
        }
    } else if animal.state_timer <= 0.0 {
        animal.state = AnimalState::Swim;
        animal.state_timer = rng.gen_range(2.0..5.0);
        animal.target_yaw = animal.yaw + rng.gen_range(-1.8..1.8);
    }

    animal.yaw = lerp_angle(animal.yaw, animal.target_yaw, (5.0 * dt).min(1.0));
    transform.rotation = Quat::from_rotation_y(animal.yaw);

    let speed = if animal.state == AnimalState::Flee {
        animal.species.flee_speed()
    } else {
        animal.species.walk_speed()
    };

    let forward = Vec3::new(-animal.yaw.sin(), 0.0, -animal.yaw.cos());
    let next_xz = pos + forward * speed * dt;
    let probe = IVec3::new(next_xz.x.floor() as i32, SEA_LEVEL - 1, next_xz.z.floor() as i32);

    if world.get_block(probe).is_liquid() {
        transform.translation.x = next_xz.x;
        transform.translation.z = next_xz.z;
        animal.velocity.x = forward.x * speed;
        animal.velocity.z = forward.z * speed;
    } else {
        animal.target_yaw = animal.yaw + rng.gen_range(1.7..3.0);
        animal.velocity.x = 0.0;
        animal.velocity.z = 0.0;
    }

    let swim_y = SEA_LEVEL as f32 - 0.55;
    transform.translation.y = transform.translation.y.lerp(swim_y, (4.0 * dt).min(1.0));
}

fn update_songbird(
    animal: &mut Animal,
    transform: &mut Transform,
    world: &VoxelWorld,
    dt: f32,
    rng: &mut impl Rng,
) {
    animal.state_timer -= dt;
    if animal.state_timer <= 0.0 {
        animal.state_timer = rng.gen_range(2.2..5.5);
        animal.target_yaw = animal.yaw + rng.gen_range(-1.4..1.4);
        let ground = world
            .generator
            .terrain_height_at(transform.translation.x as i32, transform.translation.z as i32)
            .max(SEA_LEVEL) as f32;
        animal.cruise_altitude = ground + rng.gen_range(9.0..19.0);
    }

    animal.yaw = lerp_angle(animal.yaw, animal.target_yaw, (2.2 * dt).min(1.0));
    transform.rotation = Quat::from_rotation_y(animal.yaw);

    let speed = animal.species.walk_speed();
    let forward = Vec3::new(-animal.yaw.sin(), 0.0, -animal.yaw.cos());
    let vertical_vel = (animal.cruise_altitude - transform.translation.y).clamp(-2.5, 2.5);

    animal.velocity = Vec3::new(forward.x * speed, vertical_vel, forward.z * speed);
    transform.translation += animal.velocity * dt;
}

fn animal_collides(world: &VoxelWorld, pos: Vec3, hw: f32, height: f32) -> bool {
    let min_x = (pos.x - hw).floor() as i32;
    let max_x = (pos.x + hw).floor() as i32;
    let min_y = (pos.y + 0.02).floor() as i32;
    let max_y = (pos.y + height - 0.02).floor() as i32;
    let min_z = (pos.z - hw).floor() as i32;
    let max_z = (pos.z + hw).floor() as i32;

    for y in min_y..=max_y {
        for z in min_z..=max_z {
            for x in min_x..=max_x {
                if world.get_block(IVec3::new(x, y, z)).is_solid() {
                    return true;
                }
            }
        }
    }
    false
}

#[inline]
fn lerp_angle(current: f32, target: f32, t: f32) -> f32 {
    let mut diff = (target - current) % TAU;
    if diff > PI {
        diff -= TAU;
    } else if diff < -PI {
        diff += TAU;
    }
    current + diff * t
}
