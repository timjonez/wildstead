pub mod block;
pub mod chunk;
pub mod gen;
pub mod mesh;
pub mod textures;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bevy::prelude::*;
use bevy::tasks::futures_lite::future;
use bevy::tasks::{AsyncComputeTaskPool, Task};

use block::BlockType;
use chunk::{world_to_chunk, ChunkData, CHUNK_SIZE_I32};
use gen::WorldGenerator;
use mesh::build_chunk_meshes;
use textures::build_voxel_atlas_image;

const RENDER_DISTANCE_XZ: i32 = 5;
const MIN_CHUNK_Y: i32 = 0;
const MAX_CHUNK_Y: i32 = 4;
const MAX_SPAWN_TASKS_PER_FRAME: usize = 8;
const MAX_MESH_UPDATES_PER_FRAME: usize = 6;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(VoxelWorld::new(42_1337))
            .add_systems(Startup, setup_world_materials)
            .add_systems(
                Update,
                (
                    queue_chunks_around_camera,
                    poll_chunk_gen_tasks,
                    remesh_dirty_chunks,
                )
                    .chain(),
            );
    }
}

#[derive(Resource)]
pub struct WorldMaterials {
    pub opaque: Handle<StandardMaterial>,
    pub water: Handle<StandardMaterial>,
}

#[derive(Default)]
struct ChunkVisuals {
    opaque: Option<Entity>,
    water: Option<Entity>,
}

#[derive(Component)]
struct PendingChunkGen {
    chunk_pos: IVec3,
    task: Task<ChunkData>,
}

#[derive(Resource)]
pub struct VoxelWorld {
    pub generator: Arc<WorldGenerator>,
    chunks: HashMap<IVec3, ChunkData>,
    visuals: HashMap<IVec3, ChunkVisuals>,
    in_flight: HashSet<IVec3>,
    dirty: HashSet<IVec3>,
    /// Delta edits applied by the player (persisted across saves and chunk reloads).
    pub edits: HashMap<IVec3, BlockType>,
}

impl VoxelWorld {
    pub fn new(seed: u32) -> Self {
        Self {
            generator: Arc::new(WorldGenerator::new(seed)),
            chunks: HashMap::new(),
            visuals: HashMap::new(),
            in_flight: HashSet::new(),
            dirty: HashSet::new(),
            edits: HashMap::new(),
        }
    }

    pub fn spawn_position(&self) -> Vec3 {
        let y = self.generator.terrain_height_at(0, 0).max(gen::SEA_LEVEL + 1);
        Vec3::new(0.5, y as f32 + 1.2, 0.5)
    }

    pub fn get_block(&self, world_pos: IVec3) -> BlockType {
        let (chunk_pos, local) = world_to_chunk(world_pos);
        self.chunks
            .get(&chunk_pos)
            .map(|c| c.get(local.x as usize, local.y as usize, local.z as usize))
            .unwrap_or(BlockType::Air)
    }

    pub fn is_chunk_loaded(&self, chunk_pos: IVec3) -> bool {
        self.chunks.contains_key(&chunk_pos)
    }

    pub fn set_block(&mut self, world_pos: IVec3, block: BlockType) -> bool {
        let (chunk_pos, local) = world_to_chunk(world_pos);
        let Some(chunk) = self.chunks.get_mut(&chunk_pos) else {
            return false;
        };

        let prev = chunk.get(local.x as usize, local.y as usize, local.z as usize);
        if prev == block {
            return false;
        }
        chunk.set(local.x as usize, local.y as usize, local.z as usize, block);
        self.edits.insert(world_pos, block);
        self.dirty.insert(chunk_pos);

        // Mark neighbor chunks dirty when editing on a chunk boundary (for face culling & AO).
        let max_local = (CHUNK_SIZE_I32 - 1) as u32;
        if local.x == 0 {
            self.dirty.insert(chunk_pos - IVec3::X);
        } else if local.x == max_local {
            self.dirty.insert(chunk_pos + IVec3::X);
        }
        if local.y == 0 {
            self.dirty.insert(chunk_pos - IVec3::Y);
        } else if local.y == max_local {
            self.dirty.insert(chunk_pos + IVec3::Y);
        }
        if local.z == 0 {
            self.dirty.insert(chunk_pos - IVec3::Z);
        } else if local.z == max_local {
            self.dirty.insert(chunk_pos + IVec3::Z);
        }

        true
    }

    pub fn loaded_chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// Loads saved block edits and applies them to any currently loaded chunks.
    pub fn apply_saved_edits(&mut self, edits: HashMap<IVec3, BlockType>) {
        for (world_pos, block) in edits {
            self.edits.insert(world_pos, block);
            let (chunk_pos, local) = world_to_chunk(world_pos);
            if let Some(chunk) = self.chunks.get_mut(&chunk_pos) {
                chunk.set(local.x as usize, local.y as usize, local.z as usize, block);
                self.dirty.insert(chunk_pos);
            }
        }
    }
}

fn setup_world_materials(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let atlas = images.add(build_voxel_atlas_image());

    let opaque = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(atlas.clone()),
        perceptual_roughness: 0.92,
        metallic: 0.0,
        reflectance: 0.15,
        ..default()
    });

    let water = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(atlas),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.18,
        metallic: 0.0,
        reflectance: 0.65,
        ..default()
    });

    commands.insert_resource(WorldMaterials { opaque, water });
}

fn queue_chunks_around_camera(
    mut commands: Commands,
    mut world: ResMut<VoxelWorld>,
    camera_query: Query<&GlobalTransform, With<Camera3d>>,
) {
    let center_pos = camera_query
        .get_single()
        .map(|gt| gt.translation())
        .unwrap_or(Vec3::ZERO);

    let center_chunk = IVec3::new(
        (center_pos.x.floor() as i32).div_euclid(CHUNK_SIZE_I32),
        0,
        (center_pos.z.floor() as i32).div_euclid(CHUNK_SIZE_I32),
    );

    // Unload distant chunks
    let unload_dist = RENDER_DISTANCE_XZ + 2;
    let to_unload: Vec<IVec3> = world
        .chunks
        .keys()
        .copied()
        .filter(|c| {
            (c.x - center_chunk.x).abs() > unload_dist || (c.z - center_chunk.z).abs() > unload_dist
        })
        .collect();

    for c in to_unload {
        world.chunks.remove(&c);
        world.dirty.remove(&c);
        if let Some(vis) = world.visuals.remove(&c) {
            if let Some(e) = vis.opaque {
                commands.entity(e).despawn_recursive();
            }
            if let Some(e) = vis.water {
                commands.entity(e).despawn_recursive();
            }
        }
    }

    // Collect needed chunks sorted by horizontal distance from player (nearest first!)
    let mut needed = Vec::new();
    for dx in -RENDER_DISTANCE_XZ..=RENDER_DISTANCE_XZ {
        for dz in -RENDER_DISTANCE_XZ..=RENDER_DISTANCE_XZ {
            if dx * dx + dz * dz > RENDER_DISTANCE_XZ * RENDER_DISTANCE_XZ + 2 {
                continue;
            }
            for cy in MIN_CHUNK_Y..=MAX_CHUNK_Y {
                let cpos = IVec3::new(center_chunk.x + dx, cy, center_chunk.z + dz);
                if !world.chunks.contains_key(&cpos) && !world.in_flight.contains(&cpos) {
                    needed.push((dx * dx + dz * dz, cpos));
                }
            }
        }
    }
    needed.sort_by_key(|(dist2, cpos)| (*dist2, cpos.y));

    let pool = AsyncComputeTaskPool::get();
    for (_, chunk_pos) in needed.into_iter().take(MAX_SPAWN_TASKS_PER_FRAME) {
        let gen = Arc::clone(&world.generator);
        let task = pool.spawn(async move { gen.generate_chunk(chunk_pos) });
        world.in_flight.insert(chunk_pos);
        commands.spawn(PendingChunkGen { chunk_pos, task });
    }
}

fn poll_chunk_gen_tasks(
    mut commands: Commands,
    mut world: ResMut<VoxelWorld>,
    mut tasks: Query<(Entity, &mut PendingChunkGen)>,
) {
    for (entity, mut pending) in &mut tasks {
        if let Some(mut chunk_data) = future::block_on(future::poll_once(&mut pending.task)) {
            let pos = pending.chunk_pos;
            world.in_flight.remove(&pos);

            // Replay any saved player block edits inside this chunk.
            let min = pos * CHUNK_SIZE_I32;
            let max = min + IVec3::splat(CHUNK_SIZE_I32);
            for (&wp, &block) in &world.edits {
                if wp.x >= min.x
                    && wp.x < max.x
                    && wp.y >= min.y
                    && wp.y < max.y
                    && wp.z >= min.z
                    && wp.z < max.z
                {
                    let lx = (wp.x - min.x) as usize;
                    let ly = (wp.y - min.y) as usize;
                    let lz = (wp.z - min.z) as usize;
                    chunk_data.set(lx, ly, lz, block);
                }
            }

            world.chunks.insert(pos, chunk_data);
            world.dirty.insert(pos);

            // Remesh loaded neighbors so border faces cull cleanly.
            for offset in [
                IVec3::X,
                IVec3::NEG_X,
                IVec3::Y,
                IVec3::NEG_Y,
                IVec3::Z,
                IVec3::NEG_Z,
            ] {
                let neighbor = pos + offset;
                if world.chunks.contains_key(&neighbor) {
                    world.dirty.insert(neighbor);
                }
            }

            commands.entity(entity).despawn();
        }
    }
}

fn remesh_dirty_chunks(
    mut commands: Commands,
    mut world: ResMut<VoxelWorld>,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<WorldMaterials>,
    camera_query: Query<&GlobalTransform, With<Camera3d>>,
) {
    if world.dirty.is_empty() {
        return;
    }

    let cam_pos = camera_query
        .get_single()
        .map(|gt| gt.translation())
        .unwrap_or(Vec3::ZERO);

    let mut dirty_list: Vec<IVec3> = world.dirty.iter().copied().collect();
    dirty_list.sort_by(|a, b| {
        let da = (a.as_vec3() * CHUNK_SIZE_I32 as f32).distance_squared(cam_pos);
        let db = (b.as_vec3() * CHUNK_SIZE_I32 as f32).distance_squared(cam_pos);
        da.total_cmp(&db)
    });

    for chunk_pos in dirty_list.into_iter().take(MAX_MESH_UPDATES_PER_FRAME) {
        world.dirty.remove(&chunk_pos);

        let Some(chunk) = world.chunks.get(&chunk_pos) else {
            continue;
        };
        if chunk.is_all_air() {
            if let Some(vis) = world.visuals.remove(&chunk_pos) {
                if let Some(e) = vis.opaque {
                    commands.entity(e).despawn_recursive();
                }
                if let Some(e) = vis.water {
                    commands.entity(e).despawn_recursive();
                }
            }
            continue;
        }

        let built = build_chunk_meshes(chunk_pos, |wp| world.get_block(wp));
        let world_origin = (chunk_pos * CHUNK_SIZE_I32).as_vec3();
        let entry = world.visuals.entry(chunk_pos).or_default();

        // Update opaque mesh entity
        match built.opaque {
            Some(mesh) => {
                let handle = meshes.add(mesh);
                if let Some(entity) = entry.opaque {
                    commands.entity(entity).insert(Mesh3d(handle));
                } else {
                    let entity = commands
                        .spawn((
                            Mesh3d(handle),
                            MeshMaterial3d(materials.opaque.clone()),
                            Transform::from_translation(world_origin),
                        ))
                        .id();
                    entry.opaque = Some(entity);
                }
            }
            None => {
                if let Some(entity) = entry.opaque.take() {
                    commands.entity(entity).despawn_recursive();
                }
            }
        }

        // Update water mesh entity
        match built.water {
            Some(mesh) => {
                let handle = meshes.add(mesh);
                if let Some(entity) = entry.water {
                    commands.entity(entity).insert(Mesh3d(handle));
                } else {
                    let entity = commands
                        .spawn((
                            Mesh3d(handle),
                            MeshMaterial3d(materials.water.clone()),
                            Transform::from_translation(world_origin),
                        ))
                        .id();
                    entry.water = Some(entity);
                }
            }
            None => {
                if let Some(entity) = entry.water.take() {
                    commands.entity(entity).despawn_recursive();
                }
            }
        }
    }
}
