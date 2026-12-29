pub mod ai;
pub mod model;
pub mod spawn;

use bevy::prelude::*;

use ai::update_wildlife_ai;
use model::{animate_wildlife, setup_wildlife_assets};
use spawn::{despawn_far_wildlife, spawn_wildlife_around_player, WildlifeSpawnTimer};

pub struct WildlifePlugin;

impl Plugin for WildlifePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WildlifeSpawnTimer>()
            .add_systems(Startup, setup_wildlife_assets)
            .add_systems(
                Update,
                (
                    spawn_wildlife_around_player,
                    update_wildlife_ai,
                    animate_wildlife,
                    despawn_far_wildlife,
                )
                    .chain(),
            );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimalSpecies {
    Deer,
    Rabbit,
    Fox,
    Duck,
    Songbird,
    Fish,
    Chicken,
    Bear,
}

impl AnimalSpecies {
    pub fn half_width(self) -> f32 {
        match self {
            AnimalSpecies::Deer => 0.42,
            AnimalSpecies::Rabbit => 0.20,
            AnimalSpecies::Fox => 0.28,
            AnimalSpecies::Duck => 0.24,
            AnimalSpecies::Songbird => 0.16,
            AnimalSpecies::Fish => 0.18,
            AnimalSpecies::Chicken => 0.22,
            AnimalSpecies::Bear => 0.58,
        }
    }

    pub fn height(self) -> f32 {
        match self {
            AnimalSpecies::Deer => 1.45,
            AnimalSpecies::Rabbit => 0.45,
            AnimalSpecies::Fox => 0.65,
            AnimalSpecies::Duck => 0.50,
            AnimalSpecies::Songbird => 0.30,
            AnimalSpecies::Fish => 0.24,
            AnimalSpecies::Chicken => 0.52,
            AnimalSpecies::Bear => 1.25,
        }
    }

    pub fn walk_speed(self) -> f32 {
        match self {
            AnimalSpecies::Deer => 1.8,
            AnimalSpecies::Rabbit => 2.1,
            AnimalSpecies::Fox => 2.4,
            AnimalSpecies::Duck => 1.25,
            AnimalSpecies::Songbird => 5.4,
            AnimalSpecies::Fish => 1.75,
            AnimalSpecies::Chicken => 1.35,
            AnimalSpecies::Bear => 1.55,
        }
    }

    pub fn flee_speed(self) -> f32 {
        match self {
            AnimalSpecies::Deer => 6.8,
            AnimalSpecies::Rabbit => 5.2,
            AnimalSpecies::Fox => 5.8,
            AnimalSpecies::Duck => 2.6,
            AnimalSpecies::Songbird => 7.5,
            AnimalSpecies::Fish => 4.2,
            AnimalSpecies::Chicken => 3.4,
            AnimalSpecies::Bear => 3.8,
        }
    }

    pub fn spook_radius(self) -> f32 {
        match self {
            AnimalSpecies::Deer => 10.5,
            AnimalSpecies::Rabbit => 7.5,
            AnimalSpecies::Fox => 8.0,
            AnimalSpecies::Duck => 5.5,
            AnimalSpecies::Songbird => 6.0,
            AnimalSpecies::Fish => 4.5,
            AnimalSpecies::Chicken => 4.2,
            AnimalSpecies::Bear => 6.5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimalState {
    Idle,
    Wander,
    Graze,
    Flee,
    Swim,
    Fly,
}

#[derive(Component)]
pub struct Animal {
    pub species: AnimalSpecies,
    pub state: AnimalState,
    pub state_timer: f32,
    pub yaw: f32,
    pub target_yaw: f32,
    pub velocity: Vec3,
    pub grounded: bool,
    pub anim_phase: f32,
    pub herd_id: u32,
    pub cruise_altitude: f32,
}
