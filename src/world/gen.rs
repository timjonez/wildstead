use bevy::prelude::IVec3;
use noise::{NoiseFn, Perlin};

use super::block::BlockType;
use super::chunk::{ChunkData, CHUNK_SIZE, CHUNK_SIZE_I32};

pub const SEA_LEVEL: i32 = 24;
pub const SNOW_LINE: i32 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TreeKind {
    Oak,
    Pine,
    Birch,
}

#[derive(Clone, Copy, Debug)]
struct TreeSpec {
    base_x: i32,
    base_y: i32,
    base_z: i32,
    height: i32,
    kind: TreeKind,
}

pub struct WorldGenerator {
    pub seed: u32,
    continent: Perlin,
    hills: Perlin,
    detail: Perlin,
    moisture: Perlin,
    temperature: Perlin,
}

impl WorldGenerator {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            continent: Perlin::new(seed),
            hills: Perlin::new(seed.wrapping_add(101)),
            detail: Perlin::new(seed.wrapping_add(202)),
            moisture: Perlin::new(seed.wrapping_add(303)),
            temperature: Perlin::new(seed.wrapping_add(404)),
        }
    }

    pub fn terrain_height_at(&self, wx: i32, wz: i32) -> i32 {
        let x = wx as f64;
        let z = wz as f64;

        let cont = self.continent.get([x * 0.0045, z * 0.0045]);
        let hills = self.hills.get([x * 0.015, z * 0.015]);
        let detail = self.detail.get([x * 0.045, z * 0.045]);

        // Gentle valleys and rolling wilderness ridges.
        let ridge = (1.0 - hills.abs()).powf(2.0) * 14.0 * cont.max(0.0);
        let height = 28.0 + cont * 15.0 + hills * 7.0 + detail * 2.2 + ridge;
        height.round().clamp(4.0, 68.0) as i32
    }

    fn moisture_at(&self, wx: i32, wz: i32) -> f64 {
        self.moisture.get([wx as f64 * 0.006, wz as f64 * 0.006])
    }

    fn temperature_at(&self, wx: i32, wz: i32) -> f64 {
        self.temperature
            .get([wx as f64 * 0.005, wz as f64 * 0.005])
    }

    /// Deterministically checks whether a tree is rooted at `(wx, wz)`.
    fn tree_at(&self, wx: i32, wz: i32) -> Option<TreeSpec> {
        // Keep immediate spawn clearing open and welcoming.
        if wx.abs() <= 4 && wz.abs() <= 4 {
            return None;
        }

        // Only allow trees on a 3x3 jittered cell grid so trunks never collide.
        let cell_x = wx.div_euclid(5);
        let cell_z = wz.div_euclid(5);
        let h = hash2d(cell_x, cell_z, self.seed);

        let target_x = cell_x * 5 + ((h & 3) as i32);
        let target_z = cell_z * 5 + (((h >> 2) & 3) as i32);
        if wx != target_x || wz != target_z {
            return None;
        }

        let ground_y = self.terrain_height_at(wx, wz);
        if ground_y <= SEA_LEVEL + 1 || ground_y >= SNOW_LINE - 2 {
            return None;
        }

        let moisture = self.moisture_at(wx, wz);
        let temp = self.temperature_at(wx, wz);

        // Density threshold: meadows stay open, forests get lush.
        let density_roll = ((h >> 8) & 0xFF) as f64 / 255.0;
        let forest_chance = (0.38 + moisture * 0.35).clamp(0.08, 0.72);
        if density_roll > forest_chance {
            return None;
        }

        let kind = if ground_y >= 38 || temp < -0.15 {
            TreeKind::Pine
        } else if ((h >> 16) & 0xF) < 4 {
            TreeKind::Birch
        } else {
            TreeKind::Oak
        };

        let height = match kind {
            TreeKind::Oak => 4 + ((h >> 20) & 1) as i32,
            TreeKind::Pine => 6 + ((h >> 20) & 3) as i32,
            TreeKind::Birch => 5 + ((h >> 20) & 1) as i32,
        };

        Some(TreeSpec {
            base_x: wx,
            base_y: ground_y + 1,
            base_z: wz,
            height,
            kind,
        })
    }

    pub fn generate_chunk(&self, chunk_pos: IVec3) -> ChunkData {
        let mut chunk = ChunkData::new_empty();
        let origin = chunk_pos * CHUNK_SIZE_I32;

        // Pass 1: Terrain columns
        for lx in 0..CHUNK_SIZE {
            let wx = origin.x + lx as i32;
            for lz in 0..CHUNK_SIZE {
                let wz = origin.z + lz as i32;
                let surface_y = self.terrain_height_at(wx, wz);
                let temp = self.temperature_at(wx, wz);

                for ly in 0..CHUNK_SIZE {
                    let wy = origin.y + ly as i32;
                    let block = if wy > surface_y {
                        if wy <= SEA_LEVEL {
                            BlockType::Water
                        } else {
                            BlockType::Air
                        }
                    } else if wy == surface_y {
                        if surface_y <= SEA_LEVEL - 2 {
                            BlockType::Gravel
                        } else if surface_y <= SEA_LEVEL + 1 {
                            BlockType::Sand
                        } else if surface_y >= SNOW_LINE || (surface_y >= 44 && temp < -0.25) {
                            BlockType::Snow
                        } else if surface_y >= 44 {
                            BlockType::Stone
                        } else {
                            BlockType::Grass
                        }
                    } else if wy >= surface_y - 3 {
                        if surface_y <= SEA_LEVEL + 1 {
                            BlockType::Sand
                        } else if surface_y >= 44 {
                            BlockType::Stone
                        } else {
                            BlockType::Dirt
                        }
                    } else {
                        BlockType::Stone
                    };

                    if block != BlockType::Air {
                        chunk.set(lx, ly, lz, block);
                    }
                }
            }
        }

        // Pass 2: Trees & berry bushes (check a 3-block margin around chunk so canopies cross borders cleanly)
        let margin = 3;
        for tx in (origin.x - margin)..(origin.x + CHUNK_SIZE_I32 + margin) {
            for tz in (origin.z - margin)..(origin.z + CHUNK_SIZE_I32 + margin) {
                if let Some(tree) = self.tree_at(tx, tz) {
                    stamp_tree(&mut chunk, origin, tree);
                }
            }
        }

        // Pass 3: Scatter wild berry bushes on grassy meadows
        for lx in 0..CHUNK_SIZE {
            let wx = origin.x + lx as i32;
            for lz in 0..CHUNK_SIZE {
                let wz = origin.z + lz as i32;
                let h = hash2d(wx, wz, self.seed.wrapping_add(777));
                if (h & 0xFF) < 3 {
                    let surface_y = self.terrain_height_at(wx, wz);
                    if surface_y > SEA_LEVEL + 1 && surface_y < 42 {
                        let bush_y = surface_y + 1;
                        let ly = bush_y - origin.y;
                        if (0..CHUNK_SIZE_I32).contains(&ly)
                            && chunk.get(lx, ly as usize, lz) == BlockType::Air
                        {
                            chunk.set(lx, ly as usize, lz, BlockType::BerryBush);
                        }
                    }
                }
            }
        }

        chunk
    }
}

fn stamp_tree(chunk: &mut ChunkData, origin: IVec3, tree: TreeSpec) {
    let (log, leaves) = match tree.kind {
        TreeKind::Oak => (BlockType::OakLog, BlockType::OakLeaves),
        TreeKind::Pine => (BlockType::PineLog, BlockType::PineLeaves),
        TreeKind::Birch => (BlockType::BirchLog, BlockType::BirchLeaves),
    };

    let set_if_in_chunk = |chunk: &mut ChunkData, wx: i32, wy: i32, wz: i32, block: BlockType| {
        let lx = wx - origin.x;
        let ly = wy - origin.y;
        let lz = wz - origin.z;
        if (0..CHUNK_SIZE_I32).contains(&lx)
            && (0..CHUNK_SIZE_I32).contains(&ly)
            && (0..CHUNK_SIZE_I32).contains(&lz)
        {
            let existing = chunk.get(lx as usize, ly as usize, lz as usize);
            if existing == BlockType::Air || matches!(block, BlockType::OakLog | BlockType::PineLog | BlockType::BirchLog) {
                chunk.set(lx as usize, ly as usize, lz as usize, block);
            }
        }
    };

    // Trunk
    for dy in 0..tree.height {
        set_if_in_chunk(chunk, tree.base_x, tree.base_y + dy, tree.base_z, log);
    }

    let top_y = tree.base_y + tree.height;

    match tree.kind {
        TreeKind::Oak | TreeKind::Birch => {
            for dy in -2..=1 {
                let radius: i32 = if dy <= -1 { 2 } else { 1 };
                for dx in -radius..=radius {
                    for dz in -radius..=radius {
                        if dx.abs() == 2 && dz.abs() == 2 {
                            continue;
                        }
                        if dy == 1 && (dx.abs() + dz.abs() > 1) {
                            continue;
                        }
                        set_if_in_chunk(
                            chunk,
                            tree.base_x + dx,
                            top_y + dy,
                            tree.base_z + dz,
                            leaves,
                        );
                    }
                }
            }
        }
        TreeKind::Pine => {
            // Tiered conical pine canopy
            let canopy_start = tree.base_y + 2;
            let canopy_end = top_y + 1;
            for wy in canopy_start..=canopy_end {
                let dist_from_top = canopy_end - wy;
                let radius: i32 = match dist_from_top {
                    0 => 0,
                    1 => 1,
                    2 => 1,
                    3 => 2,
                    4 => 2,
                    _ => 1,
                };
                for dx in -radius..=radius {
                    for dz in -radius..=radius {
                        if radius >= 2 && dx.abs() == 2 && dz.abs() == 2 {
                            continue;
                        }
                        set_if_in_chunk(chunk, tree.base_x + dx, wy, tree.base_z + dz, leaves);
                    }
                }
            }
        }
    }
}

#[inline]
fn hash2d(x: i32, z: i32, seed: u32) -> u32 {
    let mut h = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((z as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}
