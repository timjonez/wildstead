use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, PrimaryWindow};

use crate::atmosphere::sky::WorldClock;
use crate::homestead::campfire::{
    register_placed_light, unregister_placed_light, HomesteadStats, PlacedLightSources,
};
use crate::homestead::crafting::{CozyToast, CraftingMenuState};
use crate::homestead::farming::FarmPlots;
use crate::homestead::inventory::{Inventory, ItemKind, HOTBAR_SIZE};
use crate::world::block::BlockType;
use crate::world::VoxelWorld;

use super::controller::{block_intersects_player, CursorState, Player, PlayerCamera};

const MAX_REACH: f32 = 6.0;

#[derive(Clone, Copy, Debug)]
pub struct VoxelHit {
    pub block_pos: IVec3,
    pub normal: IVec3,
}

#[derive(Resource, Default)]
pub struct TargetedBlock {
    pub hit: Option<VoxelHit>,
}

pub fn handle_hotbar_selection(
    keys: Res<ButtonInput<KeyCode>>,
    crafting: Res<CraftingMenuState>,
    mut wheel: EventReader<MouseWheel>,
    mut inventory: ResMut<Inventory>,
) {
    if crafting.open {
        wheel.clear();
        return;
    }

    let key_slots = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    for (idx, key) in key_slots.iter().enumerate() {
        if keys.just_pressed(*key) {
            inventory.selected_slot = idx;
        }
    }

    for ev in wheel.read() {
        if ev.y > 0.0 {
            inventory.selected_slot = (inventory.selected_slot + HOTBAR_SIZE - 1) % HOTBAR_SIZE;
        } else if ev.y < 0.0 {
            inventory.selected_slot = (inventory.selected_slot + 1) % HOTBAR_SIZE;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_target_and_interact(
    mut commands: Commands,
    mut cursor: ResMut<CursorState>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut inventory: ResMut<Inventory>,
    mut stats: ResMut<HomesteadStats>,
    mut lights: ResMut<PlacedLightSources>,
    mut farms: ResMut<FarmPlots>,
    mut crafting: ResMut<CraftingMenuState>,
    mut clock: ResMut<WorldClock>,
    mut toast: ResMut<CozyToast>,
    mut world: ResMut<VoxelWorld>,
    mut targeted: ResMut<TargetedBlock>,
    cam_query: Query<&GlobalTransform, With<PlayerCamera>>,
    player_query: Query<(&Transform, &Player)>,
    mut window_query: Query<&mut Window, With<PrimaryWindow>>,
) {
    let Ok(cam_gt) = cam_query.get_single() else {
        targeted.hit = None;
        return;
    };

    let origin = cam_gt.translation();
    let dir = cam_gt.forward().as_vec3();
    targeted.hit = raycast_voxel(&world, origin, dir, MAX_REACH);

    if !cursor.captured || crafting.open {
        return;
    }

    // Right-click with food in hand eats it immediately; FishingRod casts into water
    if mouse.just_pressed(MouseButton::Right) {
        if let Some(stack) = inventory.selected_stack() {
            if stack.kind == ItemKind::FishingRod {
                // Cast along camera ray to check if aiming at water within 8 blocks
                let mut hit_water = false;
                for step in 1..=16 {
                    let probe = (origin + dir * (step as f32 * 0.5)).floor().as_ivec3();
                    if world.get_block(probe).is_liquid() {
                        hit_water = true;
                        break;
                    }
                    if world.get_block(probe).is_solid() {
                        break;
                    }
                }
                if hit_water {
                    inventory.add_item(ItemKind::RawFish, 1);
                    toast.show("Caught a fresh River Trout! Cook it by a campfire.");
                } else {
                    toast.show("Aim at a lake or river to fish.");
                }
                return;
            }
            if let Some((hunger, warmth)) = stack.kind.food_value() {
                if inventory.consume_selected(1) {
                    stats.hunger = (stats.hunger + hunger).min(100.0);
                    stats.warmth = (stats.warmth + warmth).min(100.0);
                    toast.show(format!("Ate {}", stack.kind.display_name()));
                    return;
                }
            }
        }
    }

    let Some(hit) = targeted.hit else {
        return;
    };

    if mouse.just_pressed(MouseButton::Left) {
        let broken = world.get_block(hit.block_pos);
        if world.set_block(hit.block_pos, BlockType::Air) {
            unregister_placed_light(&mut commands, &mut lights, hit.block_pos);
            if broken.is_crop() {
                farms.remove(hit.block_pos);
                if broken == BlockType::CropMature {
                    inventory.add_item(ItemKind::WildSeeds, 2);
                }
            }
            if let Some((drop_kind, drop_count)) = ItemKind::drop_for_block(broken) {
                inventory.add_item(drop_kind, drop_count);
            }
        }
    } else if mouse.just_pressed(MouseButton::Right) {
        let target_block = world.get_block(hit.block_pos);
        let player_crouching = player_query
            .get_single()
            .map(|(_, p)| p.crouching)
            .unwrap_or(false);

        // Interact with placed Bedroll (sleep until dawn + set home spawn)
        if target_block == BlockType::Bedroll && !player_crouching {
            stats.home_spawn = Some(hit.block_pos.as_vec3() + Vec3::new(0.5, 1.2, 0.5));
            if clock.time_of_day < 0.24 || clock.time_of_day > 0.72 {
                if clock.time_of_day > 0.72 {
                    clock.day += 1;
                }
                clock.time_of_day = 0.26;
                stats.warmth = 95.0;
                toast.show("Rested until dawn. Home spawn updated.");
            } else {
                toast.show("Home spawn set. Rest on your bedroll at dusk or night.");
            }
            return;
        }

        // Interact with placed Campfire to open campfire crafting/cooking
        if target_block == BlockType::Campfire && !player_crouching {
            crafting.open = true;
            crafting.near_campfire = true;
            if let Ok(mut window) = window_query.get_single_mut() {
                window.cursor_options.grab_mode = CursorGrabMode::None;
                window.cursor_options.visible = true;
                cursor.captured = false;
            }
            return;
        }

        // Plant Wild Seeds onto Grass, Dirt, or Farmland
        if let Some(stack) = inventory.selected_stack() {
            if stack.kind == ItemKind::WildSeeds
                && matches!(
                    target_block,
                    BlockType::Grass | BlockType::Dirt | BlockType::Farmland
                )
            {
                let crop_pos = hit.block_pos + IVec3::Y;
                if world.get_block(crop_pos) == BlockType::Air {
                    world.set_block(hit.block_pos, BlockType::Farmland);
                    world.set_block(crop_pos, BlockType::CropSprout);
                    farms.plant(crop_pos);
                    inventory.consume_selected(1);
                    toast.show("Planted Wild Seeds (grows faster in rain or near water)");
                    return;
                }
            }
        }

        // Place selected block from inventory
        let Some(stack) = inventory.selected_stack() else {
            return;
        };
        let Some(place_block) = stack.kind.as_block() else {
            return;
        };

        let place_pos = hit.block_pos + hit.normal;
        let blocked_by_player = player_query
            .get_single()
            .map(|(t, _)| block_intersects_player(t.translation, place_pos))
            .unwrap_or(false);

        if !blocked_by_player && world.set_block(place_pos, place_block) {
            inventory.consume_selected(1);
            register_placed_light(&mut commands, &mut lights, place_pos, place_block);
        }
    }
}

pub fn draw_target_wireframe(targeted: Res<TargetedBlock>, mut gizmos: Gizmos) {
    let Some(hit) = targeted.hit else {
        return;
    };

    let center = hit.block_pos.as_vec3() + Vec3::splat(0.5);
    gizmos.cuboid(
        Transform::from_translation(center).with_scale(Vec3::splat(1.006)),
        Color::srgba(0.12, 0.12, 0.12, 0.75),
    );
}

/// Fast 3D DDA voxel traversal returning the first selectable block hit and its face normal.
pub fn raycast_voxel(world: &VoxelWorld, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<VoxelHit> {
    let dir = dir.normalize_or_zero();
    if dir == Vec3::ZERO {
        return None;
    }

    let mut voxel = origin.floor().as_ivec3();
    let step = IVec3::new(
        if dir.x >= 0.0 { 1 } else { -1 },
        if dir.y >= 0.0 { 1 } else { -1 },
        if dir.z >= 0.0 { 1 } else { -1 },
    );

    let t_delta = Vec3::new(
        if dir.x.abs() > 1e-6 { (1.0 / dir.x).abs() } else { f32::INFINITY },
        if dir.y.abs() > 1e-6 { (1.0 / dir.y).abs() } else { f32::INFINITY },
        if dir.z.abs() > 1e-6 { (1.0 / dir.z).abs() } else { f32::INFINITY },
    );

    let next_boundary = Vec3::new(
        if dir.x >= 0.0 { voxel.x as f32 + 1.0 } else { voxel.x as f32 },
        if dir.y >= 0.0 { voxel.y as f32 + 1.0 } else { voxel.y as f32 },
        if dir.z >= 0.0 { voxel.z as f32 + 1.0 } else { voxel.z as f32 },
    );

    let mut t_max = Vec3::new(
        if dir.x.abs() > 1e-6 { (next_boundary.x - origin.x) / dir.x } else { f32::INFINITY },
        if dir.y.abs() > 1e-6 { (next_boundary.y - origin.y) / dir.y } else { f32::INFINITY },
        if dir.z.abs() > 1e-6 { (next_boundary.z - origin.z) / dir.z } else { f32::INFINITY },
    );

    let mut normal = IVec3::ZERO;
    let mut dist = 0.0;

    while dist <= max_dist {
        if world.get_block(voxel).is_selectable() && dist > 0.0 {
            return Some(VoxelHit {
                block_pos: voxel,
                normal,
            });
        }

        if t_max.x < t_max.y {
            if t_max.x < t_max.z {
                dist = t_max.x;
                t_max.x += t_delta.x;
                voxel.x += step.x;
                normal = IVec3::new(-step.x, 0, 0);
            } else {
                dist = t_max.z;
                t_max.z += t_delta.z;
                voxel.z += step.z;
                normal = IVec3::new(0, 0, -step.z);
            }
        } else if t_max.y < t_max.z {
            dist = t_max.y;
            t_max.y += t_delta.y;
            voxel.y += step.y;
            normal = IVec3::new(0, -step.y, 0);
        } else {
            dist = t_max.z;
            t_max.z += t_delta.z;
            voxel.z += step.z;
            normal = IVec3::new(0, 0, -step.z);
        }
    }

    None
}
