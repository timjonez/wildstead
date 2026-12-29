use std::collections::HashMap;

use bevy::prelude::*;

use crate::atmosphere::weather::{WeatherKind, WeatherState};
use crate::world::block::BlockType;
use crate::world::VoxelWorld;

#[derive(Resource, Default)]
pub struct FarmPlots {
    /// Maps crop world coordinate -> growth progress in `[0.0, 100.0]`.
    pub plots: HashMap<IVec3, f32>,
}

impl FarmPlots {
    pub fn plant(&mut self, pos: IVec3) {
        self.plots.insert(pos, 0.0);
    }

    pub fn remove(&mut self, pos: IVec3) {
        self.plots.remove(&pos);
    }
}

pub fn grow_farm_crops(
    time: Res<Time>,
    weather: Res<WeatherState>,
    mut plots: ResMut<FarmPlots>,
    mut world: ResMut<VoxelWorld>,
) {
    if plots.plots.is_empty() {
        return;
    }

    let dt = time.delta_secs().min(0.05);
    let rain_boost = if weather.current == WeatherKind::Rain {
        2.6
    } else {
        1.0
    };

    let positions: Vec<IVec3> = plots.plots.keys().copied().collect();
    for pos in positions {
        let current_block = world.get_block(pos);
        if !current_block.is_crop() {
            plots.plots.remove(&pos);
            continue;
        }
        if current_block == BlockType::CropMature {
            continue;
        }

        let water_boost = if is_near_water(&world, pos - IVec3::Y) {
            1.8
        } else {
            1.0
        };

        // ~50 seconds in normal sun, ~12–20 seconds near water or in rain
        let growth_rate = 1.9 * rain_boost * water_boost;
        let progress = plots.plots.entry(pos).or_insert(0.0);
        *progress = (*progress + growth_rate * dt).min(100.0);

        let target_block = if *progress >= 85.0 {
            BlockType::CropMature
        } else if *progress >= 38.0 {
            BlockType::CropGrowing
        } else {
            BlockType::CropSprout
        };

        if target_block != current_block {
            world.set_block(pos, target_block);
        }
    }
}

fn is_near_water(world: &VoxelWorld, soil_pos: IVec3) -> bool {
    for dx in -3..=3 {
        for dz in -3..=3 {
            if world
                .get_block(soil_pos + IVec3::new(dx, 0, dz))
                .is_liquid()
            {
                return true;
            }
        }
    }
    false
}
