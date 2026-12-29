use std::collections::HashMap;
use std::fs;
use std::path::Path;

use bevy::prelude::*;

use crate::atmosphere::sky::WorldClock;
use crate::atmosphere::weather::{WeatherKind, WeatherState};
use crate::homestead::campfire::{register_placed_light, HomesteadStats, PlacedLightSources};
use crate::homestead::crafting::{CozyToast, CraftingMenuState};
use crate::homestead::farming::FarmPlots;
use crate::homestead::inventory::{Inventory, ItemKind, ItemStack, HOTBAR_SIZE};
use crate::player::controller::Player;
use crate::world::block::BlockType;
use crate::world::VoxelWorld;

const SAVE_PATH: &str = "worlds/default.wildstead";
const SAVE_HEADER: &str = "WILDSTEAD_SAVE_V1";

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AutoSaveTimer>()
            .add_systems(PostStartup, load_world_on_startup)
            .add_systems(Update, handle_manual_and_auto_save);
    }
}

#[derive(Resource)]
struct AutoSaveTimer(Timer);

impl Default for AutoSaveTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(60.0, TimerMode::Repeating))
    }
}

#[derive(Debug, Default)]
pub struct SaveSnapshot {
    pub day: u32,
    pub time_of_day: f32,
    pub season_offset: u32,
    pub weather: u8,
    pub player_pos: Vec3,
    pub player_yaw: f32,
    pub player_pitch: f32,
    pub hunger: f32,
    pub warmth: f32,
    pub home_spawn: Option<Vec3>,
    pub selected_slot: usize,
    pub hotbar: [Option<ItemStack>; HOTBAR_SIZE],
    pub bag: Vec<ItemStack>,
    pub farms: HashMap<IVec3, f32>,
    pub edits: HashMap<IVec3, BlockType>,
}

pub fn serialize_snapshot(s: &SaveSnapshot) -> String {
    let mut out = String::with_capacity(2048);
    out.push_str(SAVE_HEADER);
    out.push('\n');
    out.push_str(&format!(
        "CLOCK {} {} {}\n",
        s.day, s.time_of_day, s.season_offset
    ));
    out.push_str(&format!("WEATHER {}\n", s.weather));
    out.push_str(&format!(
        "PLAYER {} {} {} {} {}\n",
        s.player_pos.x, s.player_pos.y, s.player_pos.z, s.player_yaw, s.player_pitch
    ));
    match s.home_spawn {
        Some(h) => out.push_str(&format!(
            "STATS {} {} 1 {} {} {}\n",
            s.hunger, s.warmth, h.x, h.y, h.z
        )),
        None => out.push_str(&format!("STATS {} {} 0 0 0 0\n", s.hunger, s.warmth)),
    }
    out.push_str(&format!("SELECTED {}\n", s.selected_slot));

    for (slot, item) in s.hotbar.iter().enumerate() {
        if let Some(stack) = item {
            let (tag, sub) = stack.kind.encode();
            out.push_str(&format!("HOTBAR {slot} {tag} {sub} {}\n", stack.count));
        }
    }
    for stack in &s.bag {
        let (tag, sub) = stack.kind.encode();
        out.push_str(&format!("BAG {tag} {sub} {}\n", stack.count));
    }
    for (&pos, &progress) in &s.farms {
        out.push_str(&format!("FARM {} {} {} {}\n", pos.x, pos.y, pos.z, progress));
    }
    for (&pos, &block) in &s.edits {
        out.push_str(&format!(
            "EDIT {} {} {} {}\n",
            pos.x,
            pos.y,
            pos.z,
            block.as_u8()
        ));
    }
    out
}

pub fn deserialize_snapshot(text: &str) -> Option<SaveSnapshot> {
    let mut lines = text.lines();
    if lines.next()?.trim() != SAVE_HEADER {
        return None;
    }

    let mut snap = SaveSnapshot {
        day: 1,
        time_of_day: 0.32,
        hunger: 100.0,
        warmth: 85.0,
        ..default()
    };

    for line in lines {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        match parts[0] {
            "CLOCK" if parts.len() >= 3 => {
                snap.day = parts[1].parse().unwrap_or(1);
                snap.time_of_day = parts[2].parse().unwrap_or(0.32);
                if parts.len() >= 4 {
                    snap.season_offset = parts[3].parse().unwrap_or(0);
                }
            }
            "WEATHER" if parts.len() >= 2 => {
                snap.weather = parts[1].parse().unwrap_or(0);
            }
            "PLAYER" if parts.len() >= 6 => {
                snap.player_pos = Vec3::new(
                    parts[1].parse().unwrap_or(0.5),
                    parts[2].parse().unwrap_or(35.0),
                    parts[3].parse().unwrap_or(0.5),
                );
                snap.player_yaw = parts[4].parse().unwrap_or(0.0);
                snap.player_pitch = parts[5].parse().unwrap_or(-0.12);
            }
            "STATS" if parts.len() >= 7 => {
                snap.hunger = parts[1].parse().unwrap_or(100.0);
                snap.warmth = parts[2].parse().unwrap_or(85.0);
                if parts[3] == "1" {
                    snap.home_spawn = Some(Vec3::new(
                        parts[4].parse().unwrap_or(0.5),
                        parts[5].parse().unwrap_or(35.0),
                        parts[6].parse().unwrap_or(0.5),
                    ));
                }
            }
            "SELECTED" if parts.len() >= 2 => {
                snap.selected_slot = parts[1].parse::<usize>().unwrap_or(0) % HOTBAR_SIZE;
            }
            "HOTBAR" if parts.len() >= 5 => {
                if let (Ok(slot), Ok(tag), Ok(sub), Ok(count)) = (
                    parts[1].parse::<usize>(),
                    parts[2].parse::<u8>(),
                    parts[3].parse::<u8>(),
                    parts[4].parse::<u32>(),
                ) {
                    if slot < HOTBAR_SIZE && count > 0 {
                        if let Some(kind) = ItemKind::decode(tag, sub) {
                            snap.hotbar[slot] = Some(ItemStack { kind, count });
                        }
                    }
                }
            }
            "BAG" if parts.len() >= 4 => {
                if let (Ok(tag), Ok(sub), Ok(count)) = (
                    parts[1].parse::<u8>(),
                    parts[2].parse::<u8>(),
                    parts[3].parse::<u32>(),
                ) {
                    if count > 0 {
                        if let Some(kind) = ItemKind::decode(tag, sub) {
                            snap.bag.push(ItemStack { kind, count });
                        }
                    }
                }
            }
            "FARM" if parts.len() >= 5 => {
                if let (Ok(x), Ok(y), Ok(z), Ok(prog)) = (
                    parts[1].parse::<i32>(),
                    parts[2].parse::<i32>(),
                    parts[3].parse::<i32>(),
                    parts[4].parse::<f32>(),
                ) {
                    snap.farms.insert(IVec3::new(x, y, z), prog);
                }
            }
            "EDIT" if parts.len() >= 5 => {
                if let (Ok(x), Ok(y), Ok(z), Ok(b)) = (
                    parts[1].parse::<i32>(),
                    parts[2].parse::<i32>(),
                    parts[3].parse::<i32>(),
                    parts[4].parse::<u8>(),
                ) {
                    if let Some(block) = BlockType::from_u8(b) {
                        snap.edits.insert(IVec3::new(x, y, z), block);
                    }
                }
            }
            _ => {}
        }
    }

    Some(snap)
}

#[allow(clippy::too_many_arguments)]
fn load_world_on_startup(
    mut commands: Commands,
    mut world: ResMut<VoxelWorld>,
    mut clock: ResMut<WorldClock>,
    mut weather: ResMut<WeatherState>,
    mut inventory: ResMut<Inventory>,
    mut stats: ResMut<HomesteadStats>,
    mut farms: ResMut<FarmPlots>,
    mut lights: ResMut<PlacedLightSources>,
    mut toast: ResMut<CozyToast>,
    mut player_q: Query<(&mut Player, &mut Transform)>,
) {
    let Ok(text) = fs::read_to_string(SAVE_PATH) else {
        return;
    };
    let Some(snap) = deserialize_snapshot(&text) else {
        return;
    };

    clock.day = snap.day;
    clock.time_of_day = snap.time_of_day;
    clock.season_offset = snap.season_offset;
    weather.current = WeatherKind::from_u8(snap.weather);

    inventory.selected_slot = snap.selected_slot;
    inventory.hotbar = snap.hotbar;
    inventory.bag = snap.bag;

    stats.hunger = snap.hunger;
    stats.warmth = snap.warmth;
    stats.home_spawn = snap.home_spawn;

    farms.plots = snap.farms;

    // Re-register placed Campfire & Lantern light entities
    for (&pos, &block) in &snap.edits {
        if matches!(block, BlockType::Campfire | BlockType::Lantern) {
            register_placed_light(&mut commands, &mut lights, pos, block);
        }
    }
    world.apply_saved_edits(snap.edits);

    if let Ok((mut player, mut transform)) = player_q.get_single_mut() {
        transform.translation = snap.player_pos;
        player.yaw = snap.player_yaw;
        player.pitch = snap.player_pitch;
    }

    toast.show("Loaded saved homestead");
}

#[allow(clippy::too_many_arguments)]
fn handle_manual_and_auto_save(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    crafting: Res<CraftingMenuState>,
    mut auto_save: ResMut<AutoSaveTimer>,
    world: Res<VoxelWorld>,
    clock: Res<WorldClock>,
    weather: Res<WeatherState>,
    inventory: Res<Inventory>,
    stats: Res<HomesteadStats>,
    farms: Res<FarmPlots>,
    mut toast: ResMut<CozyToast>,
    player_q: Query<(&Player, &Transform)>,
) {
    let manual = !crafting.open && keys.just_pressed(KeyCode::F5);
    let auto = auto_save.0.tick(time.delta()).just_finished();
    if !manual && !auto {
        return;
    }

    let Ok((player, transform)) = player_q.get_single() else {
        return;
    };

    let snapshot = SaveSnapshot {
        day: clock.day,
        time_of_day: clock.time_of_day,
        season_offset: clock.season_offset,
        weather: weather.current.as_u8(),
        player_pos: transform.translation,
        player_yaw: player.yaw,
        player_pitch: player.pitch,
        hunger: stats.hunger,
        warmth: stats.warmth,
        home_spawn: stats.home_spawn,
        selected_slot: inventory.selected_slot,
        hotbar: inventory.hotbar,
        bag: inventory.bag.clone(),
        farms: farms.plots.clone(),
        edits: world.edits.clone(),
    };

    let path = Path::new(SAVE_PATH);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    if fs::write(path, serialize_snapshot(&snapshot)).is_ok() && manual {
        toast.show("Homestead saved! (worlds/default.wildstead)");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_snapshot_roundtrips_cleanly() {
        let mut snap = SaveSnapshot {
            day: 4,
            time_of_day: 0.625,
            weather: WeatherKind::Rain.as_u8(),
            player_pos: Vec3::new(12.5, 34.0, -8.25),
            player_yaw: 1.25,
            player_pitch: -0.25,
            hunger: 78.5,
            warmth: 91.0,
            home_spawn: Some(Vec3::new(10.5, 33.2, -5.5)),
            selected_slot: 3,
            ..default()
        };
        snap.hotbar[0] = Some(ItemStack {
            kind: ItemKind::WarmBread,
            count: 5,
        });
        snap.edits.insert(IVec3::new(3, 30, -2), BlockType::Campfire);
        snap.farms.insert(IVec3::new(4, 31, -2), 42.5);

        let text = serialize_snapshot(&snap);
        let parsed = deserialize_snapshot(&text).expect("valid snapshot");

        assert_eq!(parsed.day, 4);
        assert_eq!(parsed.weather, WeatherKind::Rain.as_u8());
        assert_eq!(parsed.selected_slot, 3);
        assert_eq!(parsed.hotbar[0].unwrap().kind, ItemKind::WarmBread);
        assert_eq!(parsed.hotbar[0].unwrap().count, 5);
        assert_eq!(parsed.edits.get(&IVec3::new(3, 30, -2)), Some(&BlockType::Campfire));
        assert!((parsed.farms.get(&IVec3::new(4, 31, -2)).unwrap() - 42.5).abs() < 1e-3);
    }
}
