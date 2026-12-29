use bevy::prelude::IVec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BlockType {
    Air = 0,
    Grass = 1,
    Dirt = 2,
    Stone = 3,
    Sand = 4,
    Gravel = 5,
    Water = 6,
    OakLog = 7,
    OakLeaves = 8,
    PineLog = 9,
    PineLeaves = 10,
    BirchLog = 11,
    BirchLeaves = 12,
    Snow = 13,
    TimberPlank = 14,
    Cobblestone = 15,
    ClayBrick = 16,
    Thatch = 17,
    BerryBush = 18,
    Campfire = 19,
    Bedroll = 20,
    Lantern = 21,
    Glass = 22,
    Farmland = 23,
    CropSprout = 24,
    CropGrowing = 25,
    CropMature = 26,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceDir {
    PosX,
    NegX,
    PosY,
    NegY,
    PosZ,
    NegZ,
}

impl FaceDir {
    pub const ALL: [FaceDir; 6] = [
        FaceDir::PosX,
        FaceDir::NegX,
        FaceDir::PosY,
        FaceDir::NegY,
        FaceDir::PosZ,
        FaceDir::NegZ,
    ];

    #[inline]
    pub const fn normal_ivec(self) -> IVec3 {
        match self {
            FaceDir::PosX => IVec3::X,
            FaceDir::NegX => IVec3::NEG_X,
            FaceDir::PosY => IVec3::Y,
            FaceDir::NegY => IVec3::NEG_Y,
            FaceDir::PosZ => IVec3::Z,
            FaceDir::NegZ => IVec3::NEG_Z,
        }
    }

    #[inline]
    pub const fn normal_f32(self) -> [f32; 3] {
        match self {
            FaceDir::PosX => [1.0, 0.0, 0.0],
            FaceDir::NegX => [-1.0, 0.0, 0.0],
            FaceDir::PosY => [0.0, 1.0, 0.0],
            FaceDir::NegY => [0.0, -1.0, 0.0],
            FaceDir::PosZ => [0.0, 0.0, 1.0],
            FaceDir::NegZ => [0.0, 0.0, -1.0],
        }
    }

    /// Subtle directional shading to give forms natural depth even in shadow.
    #[inline]
    pub const fn shade(self) -> f32 {
        match self {
            FaceDir::PosY => 1.0,
            FaceDir::PosX | FaceDir::NegX => 0.91,
            FaceDir::PosZ | FaceDir::NegZ => 0.86,
            FaceDir::NegY => 0.72,
        }
    }
}

impl BlockType {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(BlockType::Air),
            1 => Some(BlockType::Grass),
            2 => Some(BlockType::Dirt),
            3 => Some(BlockType::Stone),
            4 => Some(BlockType::Sand),
            5 => Some(BlockType::Gravel),
            6 => Some(BlockType::Water),
            7 => Some(BlockType::OakLog),
            8 => Some(BlockType::OakLeaves),
            9 => Some(BlockType::PineLog),
            10 => Some(BlockType::PineLeaves),
            11 => Some(BlockType::BirchLog),
            12 => Some(BlockType::BirchLeaves),
            13 => Some(BlockType::Snow),
            14 => Some(BlockType::TimberPlank),
            15 => Some(BlockType::Cobblestone),
            16 => Some(BlockType::ClayBrick),
            17 => Some(BlockType::Thatch),
            18 => Some(BlockType::BerryBush),
            19 => Some(BlockType::Campfire),
            20 => Some(BlockType::Bedroll),
            21 => Some(BlockType::Lantern),
            22 => Some(BlockType::Glass),
            23 => Some(BlockType::Farmland),
            24 => Some(BlockType::CropSprout),
            25 => Some(BlockType::CropGrowing),
            26 => Some(BlockType::CropMature),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_solid(self) -> bool {
        !matches!(
            self,
            BlockType::Air
                | BlockType::Water
                | BlockType::CropSprout
                | BlockType::CropGrowing
                | BlockType::CropMature
        )
    }

    #[inline]
    pub const fn is_opaque(self) -> bool {
        !matches!(self, BlockType::Air | BlockType::Water | BlockType::Glass)
    }

    #[inline]
    pub const fn is_liquid(self) -> bool {
        matches!(self, BlockType::Water)
    }

    #[inline]
    pub const fn is_translucent_solid(self) -> bool {
        matches!(self, BlockType::Glass)
    }

    #[inline]
    pub const fn is_selectable(self) -> bool {
        !matches!(self, BlockType::Air | BlockType::Water)
    }

    #[inline]
    pub const fn is_crop(self) -> bool {
        matches!(
            self,
            BlockType::CropSprout | BlockType::CropGrowing | BlockType::CropMature
        )
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            BlockType::Air => "Air",
            BlockType::Grass => "Meadow Grass",
            BlockType::Dirt => "Loam",
            BlockType::Stone => "Limestone",
            BlockType::Sand => "River Sand",
            BlockType::Gravel => "Gravel",
            BlockType::Water => "Water",
            BlockType::OakLog => "Oak Log",
            BlockType::OakLeaves => "Oak Leaves",
            BlockType::PineLog => "Pine Log",
            BlockType::PineLeaves => "Pine Needles",
            BlockType::BirchLog => "Birch Log",
            BlockType::BirchLeaves => "Birch Leaves",
            BlockType::Snow => "Snow",
            BlockType::TimberPlank => "Timber Planks",
            BlockType::Cobblestone => "Cobblestone",
            BlockType::ClayBrick => "Clay Brick",
            BlockType::Thatch => "Thatch",
            BlockType::BerryBush => "Berry Bush",
            BlockType::Campfire => "Campfire",
            BlockType::Bedroll => "Wool Bedroll",
            BlockType::Lantern => "Brass Lantern",
            BlockType::Glass => "Window Glass",
            BlockType::Farmland => "Tilled Soil",
            BlockType::CropSprout => "Wheat Sprouts",
            BlockType::CropGrowing => "Growing Wheat",
            BlockType::CropMature => "Ripe Wheat",
        }
    }

    /// Base sRGB-ish color for UI swatches.
    pub const fn swatch_rgb(self) -> [f32; 3] {
        match self {
            BlockType::Air => [0.0, 0.0, 0.0],
            BlockType::Grass => [0.34, 0.52, 0.24],
            BlockType::Dirt => [0.43, 0.31, 0.21],
            BlockType::Stone => [0.50, 0.50, 0.49],
            BlockType::Sand => [0.76, 0.69, 0.52],
            BlockType::Gravel => [0.46, 0.44, 0.41],
            BlockType::Water => [0.18, 0.46, 0.58],
            BlockType::OakLog => [0.36, 0.25, 0.16],
            BlockType::OakLeaves => [0.23, 0.42, 0.19],
            BlockType::PineLog => [0.27, 0.18, 0.13],
            BlockType::PineLeaves => [0.14, 0.29, 0.18],
            BlockType::BirchLog => [0.80, 0.78, 0.73],
            BlockType::BirchLeaves => [0.44, 0.56, 0.24],
            BlockType::Snow => [0.91, 0.94, 0.96],
            BlockType::TimberPlank => [0.64, 0.47, 0.30],
            BlockType::Cobblestone => [0.44, 0.43, 0.41],
            BlockType::ClayBrick => [0.64, 0.32, 0.23],
            BlockType::Thatch => [0.73, 0.61, 0.34],
            BlockType::BerryBush => [0.25, 0.44, 0.22],
            BlockType::Campfire => [0.85, 0.42, 0.14],
            BlockType::Bedroll => [0.62, 0.26, 0.24],
            BlockType::Lantern => [0.92, 0.74, 0.32],
            BlockType::Glass => [0.74, 0.87, 0.92],
            BlockType::Farmland => [0.28, 0.19, 0.12],
            BlockType::CropSprout => [0.42, 0.64, 0.24],
            BlockType::CropGrowing => [0.48, 0.66, 0.22],
            BlockType::CropMature => [0.85, 0.71, 0.26],
        }
    }

    /// Natural earthy color per face with subtle deterministic world-position variation.
    pub fn face_color(self, face: FaceDir, world_pos: IVec3) -> [f32; 4] {
        let base = match (self, face) {
            (BlockType::Grass, FaceDir::PosY) => [0.33, 0.51, 0.23],
            (BlockType::Grass, FaceDir::NegY) => [0.39, 0.28, 0.19],
            (BlockType::Grass, _) => [0.42, 0.33, 0.21],
            (BlockType::OakLog, FaceDir::PosY | FaceDir::NegY) => [0.58, 0.45, 0.30],
            (BlockType::PineLog, FaceDir::PosY | FaceDir::NegY) => [0.52, 0.39, 0.26],
            (BlockType::BirchLog, FaceDir::PosY | FaceDir::NegY) => [0.70, 0.60, 0.44],
            (BlockType::BerryBush, FaceDir::PosY) => [0.36, 0.30, 0.32],
            (BlockType::Campfire, FaceDir::PosY) => [0.95, 0.52, 0.16],
            (BlockType::Campfire, _) => [0.38, 0.32, 0.28],
            (BlockType::Bedroll, FaceDir::PosY) => [0.68, 0.28, 0.25],
            (BlockType::Bedroll, _) => [0.76, 0.72, 0.64],
            (BlockType::Lantern, FaceDir::PosY | FaceDir::NegY) => [0.32, 0.28, 0.22],
            (BlockType::Lantern, _) => [0.98, 0.82, 0.38],
            _ => self.swatch_rgb(),
        };

        let jitter = pos_hash_signed(world_pos)
            * match self {
                BlockType::Grass
                | BlockType::OakLeaves
                | BlockType::PineLeaves
                | BlockType::BirchLeaves
                | BlockType::BerryBush => 0.045,
                BlockType::Stone | BlockType::Cobblestone | BlockType::Gravel => 0.04,
                BlockType::Water | BlockType::Snow | BlockType::Glass => 0.015,
                _ => 0.025,
            };

        let alpha = if self.is_liquid() {
            0.72
        } else if self.is_translucent_solid() {
            0.42
        } else {
            1.0
        };
        [
            (base[0] + jitter).clamp(0.0, 1.0),
            (base[1] + jitter * 0.9).clamp(0.0, 1.0),
            (base[2] + jitter * 0.7).clamp(0.0, 1.0),
            alpha,
        ]
    }
}

/// Deterministic fast hash in [-1.0, 1.0] for subtle natural block tinting.
#[inline]
fn pos_hash_signed(p: IVec3) -> f32 {
    let mut h = (p.x.wrapping_mul(374_761_393))
        ^ (p.y.wrapping_mul(668_265_263))
        ^ (p.z.wrapping_mul(2_147_483_647u32 as i32));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    let normalized = ((h as u32) & 0xFFFF) as f32 / 65535.0;
    normalized * 2.0 - 1.0
}
