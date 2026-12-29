use bevy::prelude::{IVec3, UVec3};

use super::block::BlockType;

pub const CHUNK_SIZE: usize = 16;
pub const CHUNK_SIZE_I32: i32 = CHUNK_SIZE as i32;
pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

#[derive(Clone)]
pub struct ChunkData {
    blocks: [BlockType; CHUNK_VOLUME],
}

impl Default for ChunkData {
    fn default() -> Self {
        Self::new_empty()
    }
}

impl ChunkData {
    pub fn new_empty() -> Self {
        Self {
            blocks: [BlockType::Air; CHUNK_VOLUME],
        }
    }

    #[inline]
    pub const fn index(x: usize, y: usize, z: usize) -> usize {
        x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize, z: usize) -> BlockType {
        self.blocks[Self::index(x, y, z)]
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, z: usize, block: BlockType) {
        self.blocks[Self::index(x, y, z)] = block;
    }

    pub fn is_all_air(&self) -> bool {
        self.blocks.iter().all(|&b| b == BlockType::Air)
    }
}

#[inline]
pub fn world_to_chunk(world_pos: IVec3) -> (IVec3, UVec3) {
    let cx = world_pos.x.div_euclid(CHUNK_SIZE_I32);
    let cy = world_pos.y.div_euclid(CHUNK_SIZE_I32);
    let cz = world_pos.z.div_euclid(CHUNK_SIZE_I32);

    let lx = world_pos.x.rem_euclid(CHUNK_SIZE_I32) as u32;
    let ly = world_pos.y.rem_euclid(CHUNK_SIZE_I32) as u32;
    let lz = world_pos.z.rem_euclid(CHUNK_SIZE_I32) as u32;

    (IVec3::new(cx, cy, cz), UVec3::new(lx, ly, lz))
}

#[allow(dead_code)]
#[inline]
pub fn chunk_to_world(chunk_pos: IVec3, local: UVec3) -> IVec3 {
    chunk_pos * CHUNK_SIZE_I32 + local.as_ivec3()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_world_coords_map_cleanly() {
        let (chunk, local) = world_to_chunk(IVec3::new(-1, 0, -17));
        assert_eq!(chunk, IVec3::new(-1, 0, -2));
        assert_eq!(local, UVec3::new(15, 0, 15));
        assert_eq!(chunk_to_world(chunk, local), IVec3::new(-1, 0, -17));
    }
}
