use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, PrimaryWindow};

use crate::homestead::crafting::CraftingMenuState;
use crate::world::chunk::world_to_chunk;
use crate::world::VoxelWorld;

pub const PLAYER_HALF_WIDTH: f32 = 0.30;
pub const PLAYER_HEIGHT: f32 = 1.80;
const EYE_HEIGHT_STANDING: f32 = 1.62;
const EYE_HEIGHT_CROUCH: f32 = 1.28;

const WALK_SPEED: f32 = 4.8;
const SPRINT_SPEED: f32 = 7.2;
const CROUCH_SPEED: f32 = 2.4;
const SWIM_SPEED: f32 = 3.4;
const GRAVITY: f32 = 24.0;
const JUMP_SPEED: f32 = 8.4;
const MOUSE_SENSITIVITY: f32 = 0.0022;

#[derive(Component)]
pub struct Player {
    pub velocity: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub grounded: bool,
    pub in_water: bool,
    pub crouching: bool,
    pub bob_timer: f32,
}

#[derive(Component)]
pub struct PlayerCamera;

#[derive(Resource, Default)]
pub struct CursorState {
    pub captured: bool,
}

pub fn spawn_player(mut commands: Commands, world: Res<VoxelWorld>) {
    let spawn_pos = world.spawn_position();

    commands
        .spawn((
            Player {
                velocity: Vec3::ZERO,
                yaw: 0.0,
                pitch: -0.12,
                grounded: false,
                in_water: false,
                crouching: false,
                bob_timer: 0.0,
            },
            Transform::from_translation(spawn_pos),
            Visibility::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                PlayerCamera,
                Camera3d::default(),
                Projection::Perspective(PerspectiveProjection {
                    fov: 70.0_f32.to_radians(),
                    near: 0.08,
                    far: 320.0,
                    ..default()
                }),
                Transform::from_xyz(0.0, EYE_HEIGHT_STANDING, 0.0),
                DistanceFog {
                    color: Color::srgba(0.75, 0.84, 0.90, 1.0),
                    falloff: FogFalloff::Linear {
                        start: 42.0,
                        end: 82.0,
                    },
                    ..default()
                },
            ));
        });
}

pub fn handle_cursor_grab(
    mut window_query: Query<&mut Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    crafting: Res<CraftingMenuState>,
    mut cursor: ResMut<CursorState>,
) {
    let Ok(mut window) = window_query.get_single_mut() else {
        return;
    };

    if crafting.open {
        return;
    }

    if keys.just_pressed(KeyCode::Escape) && cursor.captured {
        window.cursor_options.grab_mode = CursorGrabMode::None;
        window.cursor_options.visible = true;
        cursor.captured = false;
    } else if mouse.just_pressed(MouseButton::Left) && !cursor.captured {
        window.cursor_options.grab_mode = CursorGrabMode::Locked;
        window.cursor_options.visible = false;
        cursor.captured = true;
    }
}

pub fn player_look(
    mut motion_events: EventReader<MouseMotion>,
    cursor: Res<CursorState>,
    mut player_query: Query<&mut Player>,
    mut cam_query: Query<&mut Transform, With<PlayerCamera>>,
) {
    if !cursor.captured {
        motion_events.clear();
        return;
    }

    let mut delta = Vec2::ZERO;
    for ev in motion_events.read() {
        delta += ev.delta;
    }

    let Ok(mut player) = player_query.get_single_mut() else {
        return;
    };
    let Ok(mut cam_transform) = cam_query.get_single_mut() else {
        return;
    };

    if delta != Vec2::ZERO {
        player.yaw -= delta.x * MOUSE_SENSITIVITY;
        player.pitch = (player.pitch - delta.y * MOUSE_SENSITIVITY).clamp(-1.54, 1.54);
    }

    cam_transform.rotation = Quat::from_euler(EulerRot::YXZ, player.yaw, player.pitch, 0.0);
}

pub fn player_move(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    world: Res<VoxelWorld>,
    cursor: Res<CursorState>,
    mut player_query: Query<(&mut Player, &mut Transform)>,
    mut cam_query: Query<&mut Transform, (With<PlayerCamera>, Without<Player>)>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((mut player, mut transform)) = player_query.get_single_mut() else {
        return;
    };

    // Wait for the chunk under the player to load before simulating gravity.
    let feet_voxel = transform.translation.floor().as_ivec3();
    let (feet_chunk, _) = world_to_chunk(feet_voxel);
    if !world.is_chunk_loaded(feet_chunk) {
        return;
    }

    // Check water immersion at waist level.
    let waist_voxel = (transform.translation + Vec3::Y * 0.7).floor().as_ivec3();
    player.in_water = world.get_block(waist_voxel).is_liquid();

    let mut wish = Vec3::ZERO;
    if cursor.captured {
        let forward = Vec3::new(-player.yaw.sin(), 0.0, -player.yaw.cos());
        let right = Vec3::new(player.yaw.cos(), 0.0, -player.yaw.sin());

        if keys.pressed(KeyCode::KeyW) {
            wish += forward;
        }
        if keys.pressed(KeyCode::KeyS) {
            wish -= forward;
        }
        if keys.pressed(KeyCode::KeyD) {
            wish += right;
        }
        if keys.pressed(KeyCode::KeyA) {
            wish -= right;
        }
        if wish.length_squared() > 0.0 {
            wish = wish.normalize();
        }
    }

    let crouching = cursor.captured && keys.pressed(KeyCode::ControlLeft) && !player.in_water;
    player.crouching = crouching;

    let sprinting = cursor.captured && keys.pressed(KeyCode::ShiftLeft) && !crouching;
    let move_speed = if player.in_water {
        SWIM_SPEED
    } else if crouching {
        CROUCH_SPEED
    } else if sprinting {
        SPRINT_SPEED
    } else {
        WALK_SPEED
    };

    // Smooth horizontal acceleration
    let accel = if player.grounded { 18.0 } else { 7.0 };
    let target_horiz = wish * move_speed;
    player.velocity.x = player.velocity.x.lerp(target_horiz.x, (accel * dt).min(1.0));
    player.velocity.z = player.velocity.z.lerp(target_horiz.z, (accel * dt).min(1.0));

    // Vertical physics: swimming vs normal gravity
    if player.in_water {
        player.velocity.y -= GRAVITY * 0.28 * dt;
        if cursor.captured && keys.pressed(KeyCode::Space) {
            player.velocity.y = 4.2;
        }
        player.velocity.y = player.velocity.y.clamp(-4.0, 5.0);
    } else {
        player.velocity.y -= GRAVITY * dt;
        if cursor.captured && keys.pressed(KeyCode::Space) && player.grounded {
            player.velocity.y = JUMP_SPEED;
            player.grounded = false;
        }
        player.velocity.y = player.velocity.y.max(-36.0);
    }

    // Resolve X, Z, Y collisions against solid voxels.
    let mut pos = transform.translation;

    // X axis
    let next_x = Vec3::new(pos.x + player.velocity.x * dt, pos.y, pos.z);
    if !aabb_collides(&world, next_x)
        && (!crouching || !player.grounded || has_ground_below(&world, next_x))
    {
        pos.x = next_x.x;
    } else {
        player.velocity.x = 0.0;
    }

    // Z axis
    let next_z = Vec3::new(pos.x, pos.y, pos.z + player.velocity.z * dt);
    if !aabb_collides(&world, next_z)
        && (!crouching || !player.grounded || has_ground_below(&world, next_z))
    {
        pos.z = next_z.z;
    } else {
        player.velocity.z = 0.0;
    }

    // Y axis
    let next_y = Vec3::new(pos.x, pos.y + player.velocity.y * dt, pos.z);
    if !aabb_collides(&world, next_y) {
        pos.y = next_y.y;
        player.grounded = false;
    } else {
        if player.velocity.y < 0.0 {
            player.grounded = true;
            pos.y = (next_y.y.floor() + 1.0).max(pos.y.floor());
            // Snap cleanly if we were right above a block top
            if aabb_collides(&world, pos) {
                pos.y = transform.translation.y;
            }
        }
        player.velocity.y = 0.0;
    }

    transform.translation = pos;

    // Subtle camera eye-height lerp + gentle walking bob
    if let Ok(mut cam_transform) = cam_query.get_single_mut() {
        let horiz_speed = Vec2::new(player.velocity.x, player.velocity.z).length();
        if player.grounded && horiz_speed > 0.3 {
            player.bob_timer += dt * horiz_speed * 2.1;
        } else {
            player.bob_timer = 0.0;
        }
        let bob_offset = if player.grounded && horiz_speed > 0.3 {
            player.bob_timer.sin() * 0.035
        } else {
            0.0
        };
        let target_eye = if crouching {
            EYE_HEIGHT_CROUCH
        } else {
            EYE_HEIGHT_STANDING
        };
        cam_transform.translation.y = cam_transform
            .translation
            .y
            .lerp(target_eye + bob_offset, (14.0 * dt).min(1.0));
    }
}

pub fn aabb_collides(world: &VoxelWorld, pos: Vec3) -> bool {
    let min = Vec3::new(pos.x - PLAYER_HALF_WIDTH, pos.y + 0.001, pos.z - PLAYER_HALF_WIDTH);
    let max = Vec3::new(
        pos.x + PLAYER_HALF_WIDTH,
        pos.y + PLAYER_HEIGHT - 0.001,
        pos.z + PLAYER_HALF_WIDTH,
    );

    let min_x = min.x.floor() as i32;
    let max_x = max.x.floor() as i32;
    let min_y = min.y.floor() as i32;
    let max_y = max.y.floor() as i32;
    let min_z = min.z.floor() as i32;
    let max_z = max.z.floor() as i32;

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

fn has_ground_below(world: &VoxelWorld, pos: Vec3) -> bool {
    let check_y = (pos.y - 0.1).floor() as i32;
    let min_x = (pos.x - PLAYER_HALF_WIDTH).floor() as i32;
    let max_x = (pos.x + PLAYER_HALF_WIDTH).floor() as i32;
    let min_z = (pos.z - PLAYER_HALF_WIDTH).floor() as i32;
    let max_z = (pos.z + PLAYER_HALF_WIDTH).floor() as i32;

    for z in min_z..=max_z {
        for x in min_x..=max_x {
            if world.get_block(IVec3::new(x, check_y, z)).is_solid() {
                return true;
            }
        }
    }
    false
}

pub fn block_intersects_player(player_pos: Vec3, block_pos: IVec3) -> bool {
    let p_min = Vec3::new(
        player_pos.x - PLAYER_HALF_WIDTH,
        player_pos.y,
        player_pos.z - PLAYER_HALF_WIDTH,
    );
    let p_max = Vec3::new(
        player_pos.x + PLAYER_HALF_WIDTH,
        player_pos.y + PLAYER_HEIGHT,
        player_pos.z + PLAYER_HALF_WIDTH,
    );

    let b_min = block_pos.as_vec3();
    let b_max = b_min + Vec3::ONE;

    p_min.x < b_max.x
        && p_max.x > b_min.x
        && p_min.y < b_max.y
        && p_max.y > b_min.y
        && p_min.z < b_max.z
        && p_max.z > b_min.z
}
