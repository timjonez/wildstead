use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;

use crate::world::block::{BlockType, HOTBAR_BLOCKS};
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

#[derive(Resource)]
pub struct SelectedBlock {
    pub slot: usize,
}

impl Default for SelectedBlock {
    fn default() -> Self {
        Self { slot: 0 }
    }
}

impl SelectedBlock {
    pub fn block(&self) -> BlockType {
        HOTBAR_BLOCKS[self.slot % HOTBAR_BLOCKS.len()]
    }
}

pub fn handle_hotbar_selection(
    keys: Res<ButtonInput<KeyCode>>,
    mut wheel: EventReader<MouseWheel>,
    mut selected: ResMut<SelectedBlock>,
) {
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
            selected.slot = idx;
        }
    }

    for ev in wheel.read() {
        if ev.y > 0.0 {
            selected.slot = (selected.slot + HOTBAR_BLOCKS.len() - 1) % HOTBAR_BLOCKS.len();
        } else if ev.y < 0.0 {
            selected.slot = (selected.slot + 1) % HOTBAR_BLOCKS.len();
        }
    }
}

pub fn update_target_and_interact(
    cursor: Res<CursorState>,
    mouse: Res<ButtonInput<MouseButton>>,
    selected: Res<SelectedBlock>,
    mut world: ResMut<VoxelWorld>,
    mut targeted: ResMut<TargetedBlock>,
    cam_query: Query<&GlobalTransform, With<PlayerCamera>>,
    player_query: Query<&Transform, With<Player>>,
) {
    let Ok(cam_gt) = cam_query.get_single() else {
        targeted.hit = None;
        return;
    };

    let origin = cam_gt.translation();
    let dir = cam_gt.forward().as_vec3();
    targeted.hit = raycast_voxel(&world, origin, dir, MAX_REACH);

    if !cursor.captured {
        return;
    }

    let Some(hit) = targeted.hit else {
        return;
    };

    if mouse.just_pressed(MouseButton::Left) {
        world.set_block(hit.block_pos, BlockType::Air);
    } else if mouse.just_pressed(MouseButton::Right) {
        let place_pos = hit.block_pos + hit.normal;
        let blocked_by_player = player_query
            .get_single()
            .map(|t| block_intersects_player(t.translation, place_pos))
            .unwrap_or(false);

        if !blocked_by_player {
            world.set_block(place_pos, selected.block());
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
