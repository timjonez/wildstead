use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;

use super::block::{BlockType, FaceDir};
use super::chunk::{CHUNK_SIZE, CHUNK_SIZE_I32};
use super::textures::TileId;

pub struct ChunkMeshes {
    pub opaque: Option<Mesh>,
    pub water: Option<Mesh>,
}

#[derive(Default)]
struct MeshBuffers {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl MeshBuffers {
    fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    fn into_mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

/// Builds face-culled textured opaque (with per-vertex AO) and translucent meshes for a chunk.
pub fn build_chunk_meshes<F>(chunk_pos: IVec3, get_block: F) -> ChunkMeshes
where
    F: Fn(IVec3) -> BlockType,
{
    let origin = chunk_pos * CHUNK_SIZE_I32;
    let mut opaque = MeshBuffers::default();
    let mut water = MeshBuffers::default();

    for ly in 0..CHUNK_SIZE {
        for lz in 0..CHUNK_SIZE {
            for lx in 0..CHUNK_SIZE {
                let world_pos = origin + IVec3::new(lx as i32, ly as i32, lz as i32);
                let block = get_block(world_pos);
                if block == BlockType::Air {
                    continue;
                }

                let local_f = Vec3::new(lx as f32, ly as f32, lz as f32);

                if block.is_liquid() {
                    for face in FaceDir::ALL {
                        let neighbor = get_block(world_pos + face.normal_ivec());
                        if neighbor == BlockType::Air {
                            let uvs = TileId::for_face(block, face).uvs();
                            push_translucent_face(&mut water, local_f, face, uvs, true);
                        }
                    }
                    continue;
                }

                if block.is_translucent_solid() {
                    for face in FaceDir::ALL {
                        let neighbor = get_block(world_pos + face.normal_ivec());
                        if neighbor != block && !neighbor.is_opaque() {
                            let uvs = TileId::for_face(block, face).uvs();
                            push_translucent_face(&mut water, local_f, face, uvs, false);
                        }
                    }
                    continue;
                }

                let top_scale = match block {
                    BlockType::CropSprout => 0.30,
                    BlockType::CropGrowing => 0.62,
                    BlockType::CropMature => 0.90,
                    _ => 1.0,
                };

                let tint = block_tint_variation(world_pos, block);

                for face in FaceDir::ALL {
                    let neighbor = get_block(world_pos + face.normal_ivec());
                    if !neighbor.is_opaque() || block.is_crop() {
                        let uvs = TileId::for_face(block, face).uvs();
                        push_opaque_face(
                            &mut opaque,
                            local_f,
                            world_pos,
                            face,
                            uvs,
                            tint,
                            top_scale,
                            &get_block,
                        );
                    }
                }
            }
        }
    }

    ChunkMeshes {
        opaque: (!opaque.is_empty()).then(|| opaque.into_mesh()),
        water: (!water.is_empty()).then(|| water.into_mesh()),
    }
}

/// Vertex corners in counter-clockwise winding order looking at the face from outside.
/// Order: `[bottom-left, bottom-right, top-right, top-left]` matching `TileId::uvs`.
fn face_corners(face: FaceDir) -> [[f32; 3]; 4] {
    match face {
        FaceDir::PosX => [
            [1.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 1.0, 1.0],
        ],
        FaceDir::NegX => [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
            [0.0, 1.0, 0.0],
        ],
        FaceDir::PosY => [
            [0.0, 1.0, 1.0],
            [1.0, 1.0, 1.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
        FaceDir::NegY => [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
        ],
        FaceDir::PosZ => [
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ],
        FaceDir::NegZ => [
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
        ],
    }
}

#[allow(clippy::too_many_arguments)]
fn push_opaque_face<F>(
    buf: &mut MeshBuffers,
    local_origin: Vec3,
    world_pos: IVec3,
    face: FaceDir,
    uvs: [[f32; 2]; 4],
    tint: f32,
    top_scale: f32,
    get_block: &F,
) where
    F: Fn(IVec3) -> BlockType,
{
    let mut corners = face_corners(face);
    if top_scale < 0.99 {
        for c in &mut corners {
            if c[1] > 0.5 {
                c[1] = top_scale;
            }
        }
    }
    let normal = face.normal_f32();
    let face_n = face.normal_ivec();
    let face_shade = face.shade();
    let base_idx = buf.positions.len() as u32;

    let mut ao_levels = [3u8; 4];

    for (i, corner) in corners.iter().enumerate() {
        let ao = vertex_ao(world_pos, face_n, *corner, get_block);
        ao_levels[i] = ao;
        let ao_factor = match ao {
            0 => 0.54,
            1 => 0.72,
            2 => 0.87,
            _ => 1.0,
        };
        let shade = (face_shade * ao_factor * tint).clamp(0.0, 1.0);

        buf.positions.push([
            local_origin.x + corner[0],
            local_origin.y + corner[1],
            local_origin.z + corner[2],
        ]);
        buf.normals.push(normal);
        buf.uvs.push(uvs[i]);
        buf.colors.push([shade, shade, shade, 1.0]);
    }

    // Flip quad diagonal to avoid AO interpolation artifacts.
    if ao_levels[0] + ao_levels[2] > ao_levels[1] + ao_levels[3] {
        buf.indices.extend_from_slice(&[
            base_idx,
            base_idx + 1,
            base_idx + 2,
            base_idx,
            base_idx + 2,
            base_idx + 3,
        ]);
    } else {
        buf.indices.extend_from_slice(&[
            base_idx + 1,
            base_idx + 2,
            base_idx + 3,
            base_idx + 1,
            base_idx + 3,
            base_idx,
        ]);
    }
}

fn push_translucent_face(
    buf: &mut MeshBuffers,
    local_origin: Vec3,
    face: FaceDir,
    uvs: [[f32; 2]; 4],
    lower_top: bool,
) {
    let mut corners = face_corners(face);
    if lower_top {
        // Lower top surface slightly so water sits naturally inside riverbanks.
        for c in &mut corners {
            if c[1] > 0.5 {
                c[1] = 0.88;
            }
        }
    }

    let normal = face.normal_f32();
    let shade = face.shade();
    let base_idx = buf.positions.len() as u32;

    for (i, corner) in corners.iter().enumerate() {
        buf.positions.push([
            local_origin.x + corner[0],
            local_origin.y + corner[1],
            local_origin.z + corner[2],
        ]);
        buf.normals.push(normal);
        buf.uvs.push(uvs[i]);
        buf.colors.push([shade, shade, shade, 1.0]);
    }

    buf.indices.extend_from_slice(&[
        base_idx,
        base_idx + 1,
        base_idx + 2,
        base_idx,
        base_idx + 2,
        base_idx + 3,
    ]);
}

/// Computes classic 0..=3 voxel ambient occlusion for a single face corner.
fn vertex_ao<F>(world_pos: IVec3, normal: IVec3, corner: [f32; 3], get_block: &F) -> u8
where
    F: Fn(IVec3) -> BlockType,
{
    let dx = if corner[0] > 0.5 { 1 } else { -1 };
    let dy = if corner[1] > 0.5 { 1 } else { -1 };
    let dz = if corner[2] > 0.5 { 1 } else { -1 };

    let (t1, t2) = if normal.x != 0 {
        (IVec3::new(0, dy, 0), IVec3::new(0, 0, dz))
    } else if normal.y != 0 {
        (IVec3::new(dx, 0, 0), IVec3::new(0, 0, dz))
    } else {
        (IVec3::new(dx, 0, 0), IVec3::new(0, dy, 0))
    };

    let base = world_pos + normal;
    let s1 = get_block(base + t1).is_opaque();
    let s2 = get_block(base + t2).is_opaque();
    if s1 && s2 {
        return 0;
    }
    let c = get_block(base + t1 + t2).is_opaque();
    3 - (s1 as u8 + s2 as u8 + c as u8)
}

/// Subtle deterministic per-block brightness variation so repeated textured tiles feel organic.
#[inline]
fn block_tint_variation(p: IVec3, block: BlockType) -> f32 {
    let mut h = (p.x.wrapping_mul(374_761_393))
        ^ (p.y.wrapping_mul(668_265_263))
        ^ (p.z.wrapping_mul(2_147_483_647u32 as i32));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    let signed = (((h as u32) & 0xFFFF) as f32 / 65535.0) * 2.0 - 1.0;

    let strength = match block {
        BlockType::Grass
        | BlockType::OakLeaves
        | BlockType::PineLeaves
        | BlockType::BirchLeaves
        | BlockType::BerryBush => 0.055,
        BlockType::Stone | BlockType::Cobblestone | BlockType::Gravel => 0.045,
        _ => 0.025,
    };
    1.0 + signed * strength
}
