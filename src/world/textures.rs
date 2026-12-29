use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::block::{BlockType, FaceDir};

pub const TILE_SIZE: u32 = 16;
pub const ATLAS_TILES_PER_ROW: u32 = 8;
pub const ATLAS_PIXELS: u32 = TILE_SIZE * ATLAS_TILES_PER_ROW; // 128x128

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum TileId {
    GrassTop = 0,
    GrassSide = 1,
    Dirt = 2,
    Stone = 3,
    Sand = 4,
    Gravel = 5,
    Water = 6,
    Snow = 7,

    OakBark = 8,
    OakTop = 9,
    OakLeaves = 10,
    PineBark = 11,
    PineTop = 12,
    PineLeaves = 13,
    BirchBark = 14,
    BirchTop = 15,

    BirchLeaves = 16,
    TimberPlank = 17,
    Cobblestone = 18,
    ClayBrick = 19,
    Thatch = 20,
    BerryBush = 21,
    CampfireSide = 22,
    CampfireTop = 23,

    BedrollTop = 24,
    BedrollSide = 25,
    LanternSide = 26,
    LanternTop = 27,
    Glass = 28,
    Farmland = 29,
    CropSprout = 30,
    CropGrowing = 31,

    CropMature = 32,
}

impl TileId {
    pub const fn for_face(block: BlockType, face: FaceDir) -> Self {
        match (block, face) {
            (BlockType::Grass, FaceDir::PosY) => TileId::GrassTop,
            (BlockType::Grass, FaceDir::NegY) => TileId::Dirt,
            (BlockType::Grass, _) => TileId::GrassSide,
            (BlockType::Dirt, _) => TileId::Dirt,
            (BlockType::Stone, _) => TileId::Stone,
            (BlockType::Sand, _) => TileId::Sand,
            (BlockType::Gravel, _) => TileId::Gravel,
            (BlockType::Water, _) => TileId::Water,
            (BlockType::Snow, _) => TileId::Snow,
            (BlockType::OakLog, FaceDir::PosY | FaceDir::NegY) => TileId::OakTop,
            (BlockType::OakLog, _) => TileId::OakBark,
            (BlockType::OakLeaves, _) => TileId::OakLeaves,
            (BlockType::PineLog, FaceDir::PosY | FaceDir::NegY) => TileId::PineTop,
            (BlockType::PineLog, _) => TileId::PineBark,
            (BlockType::PineLeaves, _) => TileId::PineLeaves,
            (BlockType::BirchLog, FaceDir::PosY | FaceDir::NegY) => TileId::BirchTop,
            (BlockType::BirchLog, _) => TileId::BirchBark,
            (BlockType::BirchLeaves, _) => TileId::BirchLeaves,
            (BlockType::TimberPlank, _) => TileId::TimberPlank,
            (BlockType::Cobblestone, _) => TileId::Cobblestone,
            (BlockType::ClayBrick, _) => TileId::ClayBrick,
            (BlockType::Thatch, _) => TileId::Thatch,
            (BlockType::BerryBush, _) => TileId::BerryBush,
            (BlockType::Campfire, FaceDir::PosY) => TileId::CampfireTop,
            (BlockType::Campfire, _) => TileId::CampfireSide,
            (BlockType::Bedroll, FaceDir::PosY) => TileId::BedrollTop,
            (BlockType::Bedroll, _) => TileId::BedrollSide,
            (BlockType::Lantern, FaceDir::PosY | FaceDir::NegY) => TileId::LanternTop,
            (BlockType::Lantern, _) => TileId::LanternSide,
            (BlockType::Glass, _) => TileId::Glass,
            (BlockType::Farmland, FaceDir::PosY) => TileId::Farmland,
            (BlockType::Farmland, _) => TileId::Dirt,
            (BlockType::CropSprout, _) => TileId::CropSprout,
            (BlockType::CropGrowing, _) => TileId::CropGrowing,
            (BlockType::CropMature, _) => TileId::CropMature,
            (BlockType::Air, _) => TileId::Dirt,
        }
    }

    /// Returns UVs `[bottom-left, bottom-right, top-right, top-left]` matching `face_corners`.
    pub fn uvs(self) -> [[f32; 2]; 4] {
        let idx = self as u32;
        let col = idx % ATLAS_TILES_PER_ROW;
        let row = idx / ATLAS_TILES_PER_ROW;

        let step = 1.0 / ATLAS_TILES_PER_ROW as f32;
        let inset = 0.0012;

        let u0 = col as f32 * step + inset;
        let u1 = (col + 1) as f32 * step - inset;
        let v0 = row as f32 * step + inset; // top of tile in image coords
        let v1 = (row + 1) as f32 * step - inset; // bottom of tile in image coords

        [[u0, v1], [u1, v1], [u1, v0], [u0, v0]]
    }
}

/// Generates a crisp 128×128 nearest-neighbor procedural voxel texture atlas.
pub fn build_voxel_atlas_image() -> Image {
    let mut pixels = vec![255u8; (ATLAS_PIXELS * ATLAS_PIXELS * 4) as usize];

    let all_tiles = [
        TileId::GrassTop,
        TileId::GrassSide,
        TileId::Dirt,
        TileId::Stone,
        TileId::Sand,
        TileId::Gravel,
        TileId::Water,
        TileId::Snow,
        TileId::OakBark,
        TileId::OakTop,
        TileId::OakLeaves,
        TileId::PineBark,
        TileId::PineTop,
        TileId::PineLeaves,
        TileId::BirchBark,
        TileId::BirchTop,
        TileId::BirchLeaves,
        TileId::TimberPlank,
        TileId::Cobblestone,
        TileId::ClayBrick,
        TileId::Thatch,
        TileId::BerryBush,
        TileId::CampfireSide,
        TileId::CampfireTop,
        TileId::BedrollTop,
        TileId::BedrollSide,
        TileId::LanternSide,
        TileId::LanternTop,
        TileId::Glass,
        TileId::Farmland,
        TileId::CropSprout,
        TileId::CropGrowing,
        TileId::CropMature,
    ];

    for tile in all_tiles {
        let idx = tile as u32;
        let ox = (idx % ATLAS_TILES_PER_ROW) * TILE_SIZE;
        let oy = (idx / ATLAS_TILES_PER_ROW) * TILE_SIZE;

        for y in 0..TILE_SIZE {
            for x in 0..TILE_SIZE {
                let rgba = sample_tile_pixel(tile, x, y);
                let px = ox + x;
                let py = oy + y;
                let offset = ((py * ATLAS_PIXELS + px) * 4) as usize;
                pixels[offset..offset + 4].copy_from_slice(&rgba);
            }
        }
    }

    let mut image = Image::new(
        Extent3d {
            width: ATLAS_PIXELS,
            height: ATLAS_PIXELS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

fn sample_tile_pixel(tile: TileId, x: u32, y: u32) -> [u8; 4] {
    let h = px_hash(tile as u32, x, y);
    let n = (h & 0xFF) as f32 / 255.0; // [0, 1]
    let ns = n * 2.0 - 1.0; // [-1, 1]

    match tile {
        TileId::GrassTop => {
            let blade = if ((x.wrapping_mul(3) + y) & 5) == 0 { 0.05 } else { 0.0 };
            rgb(0.35 + ns * 0.05 + blade, 0.56 + ns * 0.07 + blade, 0.24 + ns * 0.04)
        }
        TileId::GrassSide => {
            let overhang = 3 + (px_hash(99, x, 0) % 4);
            if y < overhang {
                rgb(0.34 + ns * 0.05, 0.54 + ns * 0.06, 0.23 + ns * 0.04)
            } else if y == overhang {
                rgb(0.27 + ns * 0.03, 0.36 + ns * 0.04, 0.18 + ns * 0.02)
            } else {
                sample_dirt(x, y, ns)
            }
        }
        TileId::Dirt => sample_dirt(x, y, ns),
        TileId::Stone => {
            let strata = if y % 5 == 0 { -0.05 } else { 0.0 };
            let crack = if (x == 6 && y >= 5 && y <= 10) || (y == 10 && x >= 6 && x <= 11) {
                -0.10
            } else {
                0.0
            };
            let v = 0.52 + ns * 0.06 + strata + crack;
            rgb(v, v, v - 0.01)
        }
        TileId::Sand => {
            let ripple = (((x as f32 * 0.6 + (y / 3) as f32).sin()) * 0.03) + ns * 0.035;
            rgb(0.80 + ripple, 0.73 + ripple, 0.55 + ripple * 0.8)
        }
        TileId::Gravel => {
            let pebble = (px_hash(5, x / 2, y / 2) & 0xFF) as f32 / 255.0;
            let v = 0.38 + pebble * 0.22 + ns * 0.03;
            rgb(v + 0.01, v, v - 0.02)
        }
        TileId::Water => {
            let shimmer = if ((x + y * 2) % 9) == 0 { 0.09 } else { 0.0 };
            rgba(0.20 + shimmer, 0.52 + shimmer, 0.68 + shimmer, 0.78)
        }
        TileId::Snow => {
            let sparkle = if (h & 31) == 0 { 0.04 } else { 0.0 };
            rgb(0.92 + ns * 0.02 + sparkle, 0.95 + ns * 0.02 + sparkle, 0.98 + sparkle)
        }
        TileId::OakBark => sample_bark(x, y, [0.38, 0.26, 0.16], 11),
        TileId::OakTop => sample_tree_rings(x, y, [0.64, 0.50, 0.33], [0.38, 0.26, 0.16]),
        TileId::OakLeaves => sample_leaves(x, y, [0.24, 0.45, 0.19], ns),
        TileId::PineBark => sample_bark(x, y, [0.29, 0.19, 0.14], 23),
        TileId::PineTop => sample_tree_rings(x, y, [0.58, 0.43, 0.28], [0.29, 0.19, 0.14]),
        TileId::PineLeaves => sample_leaves(x, y, [0.15, 0.32, 0.19], ns),
        TileId::BirchBark => {
            let is_dash = (y % 4 == 1) && ((px_hash(77, x / 3, y) % 5) == 0);
            if is_dash {
                rgb(0.24 + ns * 0.04, 0.23 + ns * 0.04, 0.22 + ns * 0.04)
            } else {
                rgb(0.84 + ns * 0.04, 0.82 + ns * 0.04, 0.77 + ns * 0.04)
            }
        }
        TileId::BirchTop => sample_tree_rings(x, y, [0.74, 0.64, 0.47], [0.80, 0.78, 0.73]),
        TileId::BirchLeaves => sample_leaves(x, y, [0.46, 0.60, 0.25], ns),
        TileId::TimberPlank => {
            let seam_y = y % 4 == 0;
            let plank_row = y / 4;
            let seam_x = (x + plank_row * 7) % 16 == 0;
            let grain = ((px_hash(17, x / 2, y) & 0xFF) as f32 / 255.0 - 0.5) * 0.07;
            let shade = if seam_y || seam_x { -0.14 } else { grain };
            rgb(0.67 + shade, 0.50 + shade * 0.85, 0.31 + shade * 0.7)
        }
        TileId::Cobblestone => {
            let row = y / 4;
            let bx = (x + (row % 2) * 3) % 6;
            let by = y % 4;
            let mortar = bx == 0 || by == 0;
            let stone_tone = (px_hash(33, (x + (row % 2) * 3) / 6, row) & 0xFF) as f32 / 255.0;
            if mortar {
                rgb(0.30 + ns * 0.03, 0.29 + ns * 0.03, 0.28 + ns * 0.03)
            } else {
                let v = 0.42 + stone_tone * 0.16 + ns * 0.03;
                rgb(v + 0.01, v, v - 0.02)
            }
        }
        TileId::ClayBrick => {
            let row = y / 4;
            let bx = (x + (row % 2) * 4) % 8;
            let by = y % 4;
            if bx == 0 || by == 0 {
                rgb(0.76 + ns * 0.03, 0.73 + ns * 0.03, 0.66 + ns * 0.03)
            } else {
                let tone = ((px_hash(41, (x + (row % 2) * 4) / 8, row) & 0xFF) as f32 / 255.0 - 0.5) * 0.08;
                rgb(0.66 + tone + ns * 0.02, 0.33 + tone * 0.6, 0.24 + tone * 0.5)
            }
        }
        TileId::Thatch => {
            let diag = (x + y) % 3 == 0;
            let stripe = if diag { 0.06 } else { -0.04 };
            rgb(0.75 + stripe + ns * 0.04, 0.63 + stripe + ns * 0.04, 0.34 + stripe * 0.6)
        }
        TileId::BerryBush => {
            let is_berry = (px_hash(55, x / 2, y / 2) % 13) == 0 && (x % 2 == 0) && (y % 2 == 0);
            if is_berry {
                rgb(0.74 + ns * 0.06, 0.14, 0.28 + ns * 0.06)
            } else {
                sample_leaves(x, y, [0.23, 0.43, 0.20], ns)
            }
        }
        TileId::CampfireSide => {
            if y >= 10 {
                // Stone hearth ring at base
                let v = 0.38 + ns * 0.06;
                rgb(v, v - 0.01, v - 0.02)
            } else if y >= 5 {
                // Stacked firewood logs
                let bark = if y % 2 == 0 { 0.05 } else { -0.05 };
                rgb(0.36 + bark + ns * 0.03, 0.22 + bark, 0.13)
            } else {
                // Glowing ember gap at top edge
                rgb(0.90 + ns * 0.08, 0.44 + ns * 0.10, 0.12)
            }
        }
        TileId::CampfireTop => {
            let dx = x as f32 - 7.5;
            let dy = y as f32 - 7.5;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 3.6 {
                rgb(1.0, 0.78 + ns * 0.10, 0.24)
            } else if dist < 6.0 {
                rgb(0.92 + ns * 0.05, 0.38 + ns * 0.08, 0.12)
            } else {
                rgb(0.28 + ns * 0.05, 0.20 + ns * 0.03, 0.15)
            }
        }
        TileId::BedrollTop => {
            // Cozy woven red-and-cream tartan plaid
            let stripe_x = x % 4 == 0;
            let stripe_y = y % 4 == 0;
            if y < 4 {
                // Cream folded pillow end
                rgb(0.86 + ns * 0.03, 0.82 + ns * 0.03, 0.73 + ns * 0.03)
            } else if stripe_x && stripe_y {
                rgb(0.84, 0.75, 0.56)
            } else if stripe_x || stripe_y {
                rgb(0.48 + ns * 0.03, 0.18, 0.17)
            } else {
                rgb(0.68 + ns * 0.04, 0.26, 0.23)
            }
        }
        TileId::BedrollSide => {
            if y < 6 {
                rgb(0.66 + ns * 0.03, 0.26, 0.23)
            } else {
                rgb(0.74 + ns * 0.04, 0.68 + ns * 0.03, 0.56 + ns * 0.03)
            }
        }
        TileId::LanternSide => {
            let border = x <= 1 || x >= 14 || y <= 1 || y >= 14 || x == 7 || x == 8;
            if border {
                rgb(0.26 + ns * 0.03, 0.23 + ns * 0.03, 0.19)
            } else {
                rgb(0.99, 0.85 + ns * 0.06, 0.44 + ns * 0.06)
            }
        }
        TileId::LanternTop => {
            let inner = x >= 4 && x <= 11 && y >= 4 && y <= 11;
            if inner {
                rgb(0.45 + ns * 0.04, 0.38 + ns * 0.03, 0.25)
            } else {
                rgb(0.26 + ns * 0.03, 0.23 + ns * 0.03, 0.19)
            }
        }
        TileId::Glass => {
            let frame = x == 0 || x == 15 || y == 0 || y == 15;
            let glint = (x + y == 7 || x + y == 8) && x >= 3 && x <= 7;
            if frame {
                rgba(0.55, 0.46, 0.36, 0.92)
            } else if glint {
                rgba(0.95, 0.98, 1.0, 0.75)
            } else {
                rgba(0.75, 0.89, 0.95, 0.34)
            }
        }
        TileId::Farmland => {
            let furrow = y % 4 == 1 || y % 4 == 2;
            let s = if furrow { -0.07 } else { 0.04 };
            rgb(0.30 + s + ns * 0.03, 0.20 + s * 0.8 + ns * 0.02, 0.13 + s * 0.6)
        }
        TileId::CropSprout => {
            let stalk = x % 4 == 1 || x % 4 == 2;
            if stalk && y > 4 {
                rgb(0.38 + ns * 0.05, 0.64 + ns * 0.06, 0.22)
            } else {
                rgb(0.28 + ns * 0.04, 0.45 + ns * 0.05, 0.18)
            }
        }
        TileId::CropGrowing => {
            let stalk = x % 3 != 0;
            if stalk {
                rgb(0.46 + ns * 0.05, 0.68 + ns * 0.06, 0.22)
            } else {
                rgb(0.32 + ns * 0.04, 0.50 + ns * 0.04, 0.18)
            }
        }
        TileId::CropMature => {
            let head = y < 6 && x % 2 == 0;
            let stalk = x % 3 != 0;
            if head {
                rgb(0.92 + ns * 0.05, 0.76 + ns * 0.05, 0.26)
            } else if stalk {
                rgb(0.80 + ns * 0.05, 0.65 + ns * 0.05, 0.24)
            } else {
                rgb(0.64 + ns * 0.04, 0.52 + ns * 0.04, 0.20)
            }
        }
    }
}

fn sample_dirt(x: u32, y: u32, ns: f32) -> [u8; 4] {
    let speck = if (px_hash(3, x, y) & 15) == 0 { -0.08 } else { 0.0 };
    rgb(0.44 + ns * 0.05 + speck, 0.32 + ns * 0.04 + speck, 0.21 + ns * 0.03 + speck)
}

fn sample_bark(x: u32, y: u32, base: [f32; 3], seed: u32) -> [u8; 4] {
    let ridge = ((px_hash(seed, x, y / 3) & 0xFF) as f32 / 255.0 - 0.5) * 0.14;
    let groove = if x % 4 == 0 { -0.06 } else { 0.0 };
    rgb(base[0] + ridge + groove, base[1] + ridge * 0.8 + groove, base[2] + ridge * 0.6 + groove)
}

fn sample_tree_rings(x: u32, y: u32, inner: [f32; 3], bark: [f32; 3]) -> [u8; 4] {
    let dx = x as f32 - 7.5;
    let dy = y as f32 - 7.5;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist > 6.6 {
        rgb(bark[0], bark[1], bark[2])
    } else {
        let ring = if (dist as u32) % 2 == 0 { 0.05 } else { -0.05 };
        rgb(inner[0] + ring, inner[1] + ring * 0.85, inner[2] + ring * 0.7)
    }
}

fn sample_leaves(x: u32, y: u32, base: [f32; 3], ns: f32) -> [u8; 4] {
    let cluster = ((px_hash(88, x / 2, y / 2) & 0xFF) as f32 / 255.0 - 0.5) * 0.16;
    rgb(
        base[0] + cluster * 0.6 + ns * 0.03,
        base[1] + cluster + ns * 0.04,
        base[2] + cluster * 0.5 + ns * 0.03,
    )
}

#[inline]
fn rgb(r: f32, g: f32, b: f32) -> [u8; 4] {
    rgba(r, g, b, 1.0)
}

#[inline]
fn rgba(r: f32, g: f32, b: f32, a: f32) -> [u8; 4] {
    [
        (r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (b.clamp(0.0, 1.0) * 255.0).round() as u8,
        (a.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

#[inline]
fn px_hash(seed: u32, x: u32, y: u32) -> u32 {
    let mut h = seed
        .wrapping_mul(747_796_405)
        .wrapping_add(x.wrapping_mul(2_891_336_453))
        .wrapping_add(y.wrapping_mul(374_761_393));
    h = (h ^ (h >> 15)).wrapping_mul(2_246_822_519);
    h ^ (h >> 13)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_has_expected_dimensions_and_valid_uvs() {
        let img = build_voxel_atlas_image();
        assert_eq!(img.width(), ATLAS_PIXELS);
        assert_eq!(img.height(), ATLAS_PIXELS);
        let uvs = TileId::TimberPlank.uvs();
        for [u, v] in uvs {
            assert!((0.0..=1.0).contains(&u));
            assert!((0.0..=1.0).contains(&v));
        }
    }
}
