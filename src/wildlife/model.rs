use bevy::prelude::*;
use rand::Rng;

use super::{Animal, AnimalSpecies, AnimalState};

#[derive(Resource)]
pub struct WildlifeAssets {
    pub unit_cube: Handle<Mesh>,
    // Deer
    pub deer_coat: Handle<StandardMaterial>,
    pub deer_belly: Handle<StandardMaterial>,
    pub deer_antler: Handle<StandardMaterial>,
    pub dark_hoof: Handle<StandardMaterial>,
    // Rabbit
    pub rabbit_fur: Handle<StandardMaterial>,
    pub rabbit_light: Handle<StandardMaterial>,
    pub white_tail: Handle<StandardMaterial>,
    // Fox
    pub fox_fur: Handle<StandardMaterial>,
    pub fox_dark: Handle<StandardMaterial>,
    // Duck
    pub duck_body: Handle<StandardMaterial>,
    pub duck_head_green: Handle<StandardMaterial>,
    pub duck_bill: Handle<StandardMaterial>,
    // Songbirds
    pub bird_robin: Handle<StandardMaterial>,
    pub bird_breast: Handle<StandardMaterial>,
    pub bird_blue: Handle<StandardMaterial>,
    pub bird_sparrow: Handle<StandardMaterial>,
    // Fish, Chicken, Bear
    pub fish_body: Handle<StandardMaterial>,
    pub fish_fin: Handle<StandardMaterial>,
    pub chicken_cream: Handle<StandardMaterial>,
    pub chicken_comb: Handle<StandardMaterial>,
    pub bear_coat: Handle<StandardMaterial>,
    pub bear_muzzle: Handle<StandardMaterial>,
}

#[derive(Component)]
pub struct LegPivot {
    pub phase_offset: f32,
    pub swing_scale: f32,
}

#[derive(Component)]
pub struct HeadPivot {
    pub base_pitch: f32,
}

#[derive(Component)]
pub struct WingPivot {
    pub side: f32, // -1.0 left, 1.0 right
}

#[derive(Component)]
pub struct BodyRoot {
    pub base_y: f32,
}

pub fn setup_wildlife_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let unit_cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let mut matte = |r: f32, g: f32, b: f32| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            perceptual_roughness: 0.9,
            metallic: 0.0,
            ..default()
        })
    };

    commands.insert_resource(WildlifeAssets {
        unit_cube,
        deer_coat: matte(0.56, 0.40, 0.25),
        deer_belly: matte(0.80, 0.74, 0.63),
        deer_antler: matte(0.75, 0.68, 0.56),
        dark_hoof: matte(0.18, 0.14, 0.12),
        rabbit_fur: matte(0.54, 0.47, 0.39),
        rabbit_light: matte(0.68, 0.61, 0.52),
        white_tail: matte(0.93, 0.92, 0.89),
        fox_fur: matte(0.77, 0.36, 0.15),
        fox_dark: matte(0.17, 0.14, 0.13),
        duck_body: matte(0.47, 0.42, 0.37),
        duck_head_green: matte(0.14, 0.38, 0.25),
        duck_bill: matte(0.84, 0.65, 0.18),
        bird_robin: matte(0.32, 0.29, 0.26),
        bird_breast: matte(0.76, 0.35, 0.22),
        bird_blue: matte(0.28, 0.49, 0.74),
        bird_sparrow: matte(0.52, 0.43, 0.32),
        fish_body: matte(0.32, 0.56, 0.58),
        fish_fin: matte(0.70, 0.52, 0.42),
        chicken_cream: matte(0.92, 0.89, 0.82),
        chicken_comb: matte(0.78, 0.22, 0.20),
        bear_coat: matte(0.21, 0.16, 0.13),
        bear_muzzle: matte(0.45, 0.36, 0.27),
    });
}

/// Spawns a complete articulated procedural voxel animal at `pos`.
pub fn spawn_animal_entity(
    commands: &mut Commands,
    assets: &WildlifeAssets,
    species: AnimalSpecies,
    pos: Vec3,
    herd_id: u32,
    rng: &mut impl Rng,
) -> Entity {
    let yaw = rng.gen_range(0.0..std::f32::consts::TAU);
    let initial_state = match species {
        AnimalSpecies::Duck | AnimalSpecies::Fish => AnimalState::Swim,
        AnimalSpecies::Songbird => AnimalState::Fly,
        _ => AnimalState::Wander,
    };

    let cruise_altitude = if species == AnimalSpecies::Songbird {
        pos.y
    } else {
        0.0
    };

    let entity = commands
        .spawn((
            Animal {
                species,
                state: initial_state,
                state_timer: rng.gen_range(2.5..6.5),
                yaw,
                target_yaw: yaw,
                velocity: Vec3::ZERO,
                grounded: false,
                anim_phase: rng.gen_range(0.0..6.28),
                herd_id,
                cruise_altitude,
            },
            Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::default(),
        ))
        .id();

    let is_stag = rng.gen_bool(0.38);
    let bird_variant = rng.gen_range(0..3);
    let rabbit_light = rng.gen_bool(0.45);
    let is_drake = rng.gen_bool(0.55);

    commands.entity(entity).with_children(|root| match species {
        AnimalSpecies::Deer => build_deer(root, assets, is_stag),
        AnimalSpecies::Rabbit => build_rabbit(root, assets, rabbit_light),
        AnimalSpecies::Fox => build_fox(root, assets),
        AnimalSpecies::Duck => build_duck(root, assets, is_drake),
        AnimalSpecies::Songbird => build_songbird(root, assets, bird_variant),
        AnimalSpecies::Fish => build_fish(root, assets),
        AnimalSpecies::Chicken => build_chicken(root, assets, rabbit_light),
        AnimalSpecies::Bear => build_bear(root, assets),
    });

    entity
}

fn spawn_box(
    parent: &mut ChildBuilder,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    pos: Vec3,
    size: Vec3,
) {
    parent.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation(pos).with_scale(size),
    ));
}

fn build_deer(root: &mut ChildBuilder, a: &WildlifeAssets, is_stag: bool) {
    let body_y = 0.86;
    root.spawn((
        BodyRoot { base_y: body_y },
        Transform::from_xyz(0.0, body_y, 0.0),
        Visibility::default(),
    ))
    .with_children(|body| {
        // Torso
        spawn_box(body, &a.unit_cube, &a.deer_coat, Vec3::ZERO, Vec3::new(0.46, 0.44, 0.96));
        spawn_box(body, &a.unit_cube, &a.deer_belly, Vec3::new(0.0, -0.17, 0.0), Vec3::new(0.38, 0.14, 0.84));
        // White tail
        spawn_box(body, &a.unit_cube, &a.white_tail, Vec3::new(0.0, 0.08, 0.52), Vec3::new(0.14, 0.18, 0.12));

        // Neck + Head pivot (pitches down when grazing)
        body.spawn((
            HeadPivot { base_pitch: 0.0 },
            Transform::from_xyz(0.0, 0.14, -0.42),
            Visibility::default(),
        ))
        .with_children(|head| {
            // Neck
            spawn_box(head, &a.unit_cube, &a.deer_coat, Vec3::new(0.0, 0.24, -0.06), Vec3::new(0.20, 0.46, 0.22));
            // Head
            spawn_box(head, &a.unit_cube, &a.deer_coat, Vec3::new(0.0, 0.48, -0.20), Vec3::new(0.22, 0.22, 0.34));
            // Nose
            spawn_box(head, &a.unit_cube, &a.dark_hoof, Vec3::new(0.0, 0.45, -0.38), Vec3::new(0.10, 0.08, 0.06));
            // Ears
            spawn_box(head, &a.unit_cube, &a.deer_coat, Vec3::new(-0.14, 0.62, -0.08), Vec3::new(0.07, 0.16, 0.08));
            spawn_box(head, &a.unit_cube, &a.deer_coat, Vec3::new(0.14, 0.62, -0.08), Vec3::new(0.07, 0.16, 0.08));

            if is_stag {
                for side in [-1.0_f32, 1.0_f32] {
                    spawn_box(head, &a.unit_cube, &a.deer_antler, Vec3::new(side * 0.11, 0.72, -0.10), Vec3::new(0.04, 0.28, 0.04));
                    spawn_box(head, &a.unit_cube, &a.deer_antler, Vec3::new(side * 0.20, 0.80, -0.14), Vec3::new(0.16, 0.04, 0.04));
                    spawn_box(head, &a.unit_cube, &a.deer_antler, Vec3::new(side * 0.26, 0.90, -0.14), Vec3::new(0.04, 0.18, 0.04));
                }
            }
        });
    });

    // 4 slender legs
    let leg_positions = [
        (Vec3::new(-0.15, 0.68, -0.34), 0.0),
        (Vec3::new(0.15, 0.68, -0.34), std::f32::consts::PI),
        (Vec3::new(-0.15, 0.68, 0.34), std::f32::consts::PI),
        (Vec3::new(0.15, 0.68, 0.34), 0.0),
    ];
    for (hip, phase) in leg_positions {
        root.spawn((
            LegPivot {
                phase_offset: phase,
                swing_scale: 0.65,
            },
            Transform::from_translation(hip),
            Visibility::default(),
        ))
        .with_children(|leg| {
            spawn_box(leg, &a.unit_cube, &a.deer_coat, Vec3::new(0.0, -0.30, 0.0), Vec3::new(0.10, 0.56, 0.10));
            spawn_box(leg, &a.unit_cube, &a.dark_hoof, Vec3::new(0.0, -0.62, 0.0), Vec3::new(0.10, 0.10, 0.11));
        });
    }
}

fn build_rabbit(root: &mut ChildBuilder, a: &WildlifeAssets, light_coat: bool) {
    let fur = if light_coat { &a.rabbit_light } else { &a.rabbit_fur };
    let body_y = 0.20;
    root.spawn((
        BodyRoot { base_y: body_y },
        Transform::from_xyz(0.0, body_y, 0.0),
        Visibility::default(),
    ))
    .with_children(|body| {
        spawn_box(body, &a.unit_cube, fur, Vec3::ZERO, Vec3::new(0.24, 0.22, 0.34));
        // Cotton tail
        spawn_box(body, &a.unit_cube, &a.white_tail, Vec3::new(0.0, 0.03, 0.20), Vec3::new(0.10, 0.10, 0.10));

        // Head + tall ears
        body.spawn((
            HeadPivot { base_pitch: 0.0 },
            Transform::from_xyz(0.0, 0.08, -0.18),
            Visibility::default(),
        ))
        .with_children(|head| {
            spawn_box(head, &a.unit_cube, fur, Vec3::new(0.0, 0.04, -0.04), Vec3::new(0.18, 0.17, 0.20));
            spawn_box(head, &a.unit_cube, fur, Vec3::new(-0.06, 0.22, 0.0), Vec3::new(0.05, 0.20, 0.06));
            spawn_box(head, &a.unit_cube, fur, Vec3::new(0.06, 0.22, 0.0), Vec3::new(0.05, 0.20, 0.06));
        });
    });

    for (x, z, phase) in [(-0.09, 0.08, 0.0), (0.09, 0.08, 0.0), (-0.08, -0.10, 3.14), (0.08, -0.10, 3.14)] {
        root.spawn((
            LegPivot {
                phase_offset: phase,
                swing_scale: 0.55,
            },
            Transform::from_xyz(x, 0.12, z),
            Visibility::default(),
        ))
        .with_children(|leg| {
            spawn_box(leg, &a.unit_cube, fur, Vec3::new(0.0, -0.06, 0.0), Vec3::new(0.07, 0.12, 0.10));
        });
    }
}

fn build_fox(root: &mut ChildBuilder, a: &WildlifeAssets) {
    let body_y = 0.42;
    root.spawn((
        BodyRoot { base_y: body_y },
        Transform::from_xyz(0.0, body_y, 0.0),
        Visibility::default(),
    ))
    .with_children(|body| {
        spawn_box(body, &a.unit_cube, &a.fox_fur, Vec3::ZERO, Vec3::new(0.30, 0.28, 0.68));
        spawn_box(body, &a.unit_cube, &a.white_tail, Vec3::new(0.0, -0.09, -0.12), Vec3::new(0.24, 0.10, 0.34));
        // Bushy white-tipped tail
        spawn_box(body, &a.unit_cube, &a.fox_fur, Vec3::new(0.0, 0.02, 0.50), Vec3::new(0.16, 0.16, 0.38));
        spawn_box(body, &a.unit_cube, &a.white_tail, Vec3::new(0.0, 0.02, 0.72), Vec3::new(0.14, 0.14, 0.14));

        body.spawn((
            HeadPivot { base_pitch: 0.0 },
            Transform::from_xyz(0.0, 0.08, -0.36),
            Visibility::default(),
        ))
        .with_children(|head| {
            spawn_box(head, &a.unit_cube, &a.fox_fur, Vec3::new(0.0, 0.04, -0.08), Vec3::new(0.24, 0.21, 0.24));
            spawn_box(head, &a.unit_cube, &a.white_tail, Vec3::new(0.0, -0.02, -0.22), Vec3::new(0.12, 0.10, 0.14));
            spawn_box(head, &a.unit_cube, &a.fox_dark, Vec3::new(0.0, 0.0, -0.30), Vec3::new(0.06, 0.05, 0.04));
            // Ears
            spawn_box(head, &a.unit_cube, &a.fox_dark, Vec3::new(-0.09, 0.19, -0.04), Vec3::new(0.06, 0.12, 0.05));
            spawn_box(head, &a.unit_cube, &a.fox_dark, Vec3::new(0.09, 0.19, -0.04), Vec3::new(0.06, 0.12, 0.05));
        });
    });

    let legs = [
        (Vec3::new(-0.10, 0.30, -0.22), 0.0),
        (Vec3::new(0.10, 0.30, -0.22), std::f32::consts::PI),
        (Vec3::new(-0.10, 0.30, 0.22), std::f32::consts::PI),
        (Vec3::new(0.10, 0.30, 0.22), 0.0),
    ];
    for (hip, phase) in legs {
        root.spawn((
            LegPivot {
                phase_offset: phase,
                swing_scale: 0.70,
            },
            Transform::from_translation(hip),
            Visibility::default(),
        ))
        .with_children(|leg| {
            spawn_box(leg, &a.unit_cube, &a.fox_dark, Vec3::new(0.0, -0.15, 0.0), Vec3::new(0.08, 0.30, 0.08));
        });
    }
}

fn build_duck(root: &mut ChildBuilder, a: &WildlifeAssets, is_drake: bool) {
    let head_mat = if is_drake { &a.duck_head_green } else { &a.duck_body };
    root.spawn((
        BodyRoot { base_y: 0.16 },
        Transform::from_xyz(0.0, 0.16, 0.0),
        Visibility::default(),
    ))
    .with_children(|body| {
        spawn_box(body, &a.unit_cube, &a.duck_body, Vec3::ZERO, Vec3::new(0.30, 0.22, 0.44));
        spawn_box(body, &a.unit_cube, &a.duck_body, Vec3::new(0.0, 0.06, 0.24), Vec3::new(0.18, 0.10, 0.12));

        body.spawn((
            HeadPivot { base_pitch: 0.0 },
            Transform::from_xyz(0.0, 0.12, -0.18),
            Visibility::default(),
        ))
        .with_children(|head| {
            spawn_box(head, &a.unit_cube, head_mat, Vec3::new(0.0, 0.10, -0.02), Vec3::new(0.18, 0.18, 0.18));
            spawn_box(head, &a.unit_cube, &a.duck_bill, Vec3::new(0.0, 0.07, -0.15), Vec3::new(0.11, 0.05, 0.12));
        });
    });
}

fn build_songbird(root: &mut ChildBuilder, a: &WildlifeAssets, variant: usize) {
    let (body_mat, chest_mat) = match variant {
        0 => (&a.bird_robin, &a.bird_breast),
        1 => (&a.bird_blue, &a.white_tail),
        _ => (&a.bird_sparrow, &a.rabbit_light),
    };

    root.spawn((
        BodyRoot { base_y: 0.0 },
        Transform::IDENTITY,
        Visibility::default(),
    ))
    .with_children(|body| {
        spawn_box(body, &a.unit_cube, body_mat, Vec3::ZERO, Vec3::new(0.14, 0.13, 0.24));
        spawn_box(body, &a.unit_cube, chest_mat, Vec3::new(0.0, -0.02, -0.03), Vec3::new(0.12, 0.10, 0.14));
        spawn_box(body, &a.unit_cube, body_mat, Vec3::new(0.0, 0.06, -0.14), Vec3::new(0.11, 0.11, 0.12));
        spawn_box(body, &a.unit_cube, &a.duck_bill, Vec3::new(0.0, 0.05, -0.22), Vec3::new(0.04, 0.03, 0.07));
        spawn_box(body, &a.unit_cube, body_mat, Vec3::new(0.0, 0.02, 0.17), Vec3::new(0.08, 0.03, 0.14));

        for side in [-1.0_f32, 1.0_f32] {
            body.spawn((
                WingPivot { side },
                Transform::from_xyz(side * 0.07, 0.03, 0.0),
                Visibility::default(),
            ))
            .with_children(|wing| {
                spawn_box(wing, &a.unit_cube, body_mat, Vec3::new(side * 0.14, 0.0, 0.0), Vec3::new(0.28, 0.03, 0.14));
            });
        }
    });
}

fn build_fish(root: &mut ChildBuilder, a: &WildlifeAssets) {
    root.spawn((
        BodyRoot { base_y: 0.0 },
        Transform::IDENTITY,
        Visibility::default(),
    ))
    .with_children(|body| {
        spawn_box(body, &a.unit_cube, &a.fish_body, Vec3::ZERO, Vec3::new(0.14, 0.20, 0.44));
        spawn_box(body, &a.unit_cube, &a.fish_fin, Vec3::new(0.0, 0.14, 0.02), Vec3::new(0.04, 0.10, 0.18));
        spawn_box(body, &a.unit_cube, &a.fish_fin, Vec3::new(0.0, 0.0, 0.29), Vec3::new(0.05, 0.22, 0.14));
    });
}

fn build_chicken(root: &mut ChildBuilder, a: &WildlifeAssets, speckled: bool) {
    let coat = if speckled { &a.rabbit_light } else { &a.chicken_cream };
    root.spawn((
        BodyRoot { base_y: 0.28 },
        Transform::from_xyz(0.0, 0.28, 0.0),
        Visibility::default(),
    ))
    .with_children(|body| {
        spawn_box(body, &a.unit_cube, coat, Vec3::ZERO, Vec3::new(0.26, 0.24, 0.34));
        spawn_box(body, &a.unit_cube, coat, Vec3::new(0.0, 0.09, 0.19), Vec3::new(0.14, 0.14, 0.10));

        body.spawn((
            HeadPivot { base_pitch: 0.0 },
            Transform::from_xyz(0.0, 0.14, -0.16),
            Visibility::default(),
        ))
        .with_children(|head| {
            spawn_box(head, &a.unit_cube, coat, Vec3::new(0.0, 0.09, -0.02), Vec3::new(0.16, 0.16, 0.16));
            spawn_box(head, &a.unit_cube, &a.chicken_comb, Vec3::new(0.0, 0.19, -0.02), Vec3::new(0.05, 0.07, 0.10));
            spawn_box(head, &a.unit_cube, &a.duck_bill, Vec3::new(0.0, 0.07, -0.13), Vec3::new(0.07, 0.05, 0.08));
        });
    });

    for (x, phase) in [(-0.07, 0.0), (0.07, std::f32::consts::PI)] {
        root.spawn((
            LegPivot {
                phase_offset: phase,
                swing_scale: 0.65,
            },
            Transform::from_xyz(x, 0.18, 0.0),
            Visibility::default(),
        ))
        .with_children(|leg| {
            spawn_box(leg, &a.unit_cube, &a.duck_bill, Vec3::new(0.0, -0.09, 0.0), Vec3::new(0.05, 0.18, 0.05));
        });
    }
}

fn build_bear(root: &mut ChildBuilder, a: &WildlifeAssets) {
    root.spawn((
        BodyRoot { base_y: 0.72 },
        Transform::from_xyz(0.0, 0.72, 0.0),
        Visibility::default(),
    ))
    .with_children(|body| {
        spawn_box(body, &a.unit_cube, &a.bear_coat, Vec3::ZERO, Vec3::new(0.76, 0.62, 1.24));
        spawn_box(body, &a.unit_cube, &a.bear_coat, Vec3::new(0.0, 0.05, 0.65), Vec3::new(0.16, 0.16, 0.12));

        body.spawn((
            HeadPivot { base_pitch: 0.0 },
            Transform::from_xyz(0.0, 0.10, -0.62),
            Visibility::default(),
        ))
        .with_children(|head| {
            spawn_box(head, &a.unit_cube, &a.bear_coat, Vec3::new(0.0, 0.04, -0.16), Vec3::new(0.46, 0.42, 0.42));
            spawn_box(head, &a.unit_cube, &a.bear_muzzle, Vec3::new(0.0, -0.03, -0.40), Vec3::new(0.24, 0.20, 0.20));
            spawn_box(head, &a.unit_cube, &a.dark_hoof, Vec3::new(0.0, 0.02, -0.51), Vec3::new(0.10, 0.08, 0.05));
            spawn_box(head, &a.unit_cube, &a.bear_coat, Vec3::new(-0.19, 0.27, -0.12), Vec3::new(0.12, 0.12, 0.08));
            spawn_box(head, &a.unit_cube, &a.bear_coat, Vec3::new(0.19, 0.27, -0.12), Vec3::new(0.12, 0.12, 0.08));
        });
    });

    let legs = [
        (Vec3::new(-0.24, 0.48, -0.40), 0.0),
        (Vec3::new(0.24, 0.48, -0.40), std::f32::consts::PI),
        (Vec3::new(-0.24, 0.48, 0.40), std::f32::consts::PI),
        (Vec3::new(0.24, 0.48, 0.40), 0.0),
    ];
    for (hip, phase) in legs {
        root.spawn((
            LegPivot {
                phase_offset: phase,
                swing_scale: 0.50,
            },
            Transform::from_translation(hip),
            Visibility::default(),
        ))
        .with_children(|leg| {
            spawn_box(leg, &a.unit_cube, &a.bear_coat, Vec3::new(0.0, -0.24, 0.0), Vec3::new(0.22, 0.48, 0.22));
        });
    }
}

/// Drives procedural leg cycles, grazing head dips, rabbit hops, duck water bobbing, and wing flaps.
pub fn animate_wildlife(
    time: Res<Time>,
    mut animals: Query<(&mut Animal, &Children)>,
    children_q: Query<&Children>,
    mut leg_q: Query<(&LegPivot, &mut Transform), (Without<HeadPivot>, Without<WingPivot>, Without<BodyRoot>)>,
    mut head_q: Query<(&HeadPivot, &mut Transform), (Without<LegPivot>, Without<WingPivot>, Without<BodyRoot>)>,
    mut wing_q: Query<(&WingPivot, &mut Transform), (Without<LegPivot>, Without<HeadPivot>, Without<BodyRoot>)>,
    mut body_q: Query<(&BodyRoot, &mut Transform), (Without<LegPivot>, Without<HeadPivot>, Without<WingPivot>)>,
) {
    let dt = time.delta_secs().min(0.05);

    for (mut animal, root_children) in &mut animals {
        let horiz_speed = Vec2::new(animal.velocity.x, animal.velocity.z).length();
        let phase_rate = match animal.species {
            AnimalSpecies::Songbird => 16.0,
            AnimalSpecies::Duck => 2.6,
            AnimalSpecies::Rabbit => (horiz_speed * 3.8).max(0.0),
            _ => horiz_speed * 2.8,
        };
        animal.anim_phase += dt * phase_rate;

        let is_moving = horiz_speed > 0.15;
        let is_grazing = animal.state == AnimalState::Graze;

        // Animate direct children (legs & body root) and nested children (head & wings)
        for &child in root_children.iter() {
            if let Ok((leg, mut t)) = leg_q.get_mut(child) {
                let target = if is_moving {
                    (animal.anim_phase + leg.phase_offset).sin() * leg.swing_scale
                } else {
                    0.0
                };
                t.rotation = t.rotation.slerp(Quat::from_rotation_x(target), (14.0 * dt).min(1.0));
            }

            if let Ok((body_root, mut t)) = body_q.get_mut(child) {
                let bob = match animal.species {
                    AnimalSpecies::Rabbit if is_moving => animal.anim_phase.sin().abs() * 0.16,
                    AnimalSpecies::Duck => animal.anim_phase.sin() * 0.035,
                    _ if is_moving => (animal.anim_phase * 2.0).sin().abs() * 0.025,
                    _ => 0.0,
                };
                t.translation.y = body_root.base_y + bob;

                if let Ok(grandkids) = children_q.get(child) {
                    for &gk in grandkids.iter() {
                        if let Ok((head, mut ht)) = head_q.get_mut(gk) {
                            let target_pitch = if is_grazing {
                                -0.78 + (time.elapsed_secs() * 3.5).sin() * 0.06
                            } else {
                                head.base_pitch
                            };
                            ht.rotation = ht
                                .rotation
                                .slerp(Quat::from_rotation_x(target_pitch), (6.0 * dt).min(1.0));
                        }
                        if let Ok((wing, mut wt)) = wing_q.get_mut(gk) {
                            let flap = animal.anim_phase.sin() * 0.68 * wing.side;
                            wt.rotation = Quat::from_rotation_z(flap);
                        }
                    }
                }
            }
        }
    }
}
