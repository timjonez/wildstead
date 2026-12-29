use bevy::prelude::*;

use crate::world::block::BlockType;

pub const HOTBAR_SIZE: usize = 9;
pub const MAX_STACK: u32 = 99;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemKind {
    Block(BlockType),
    WildBerries,
    RoastedBerries,
    HeartyStew,
    PlantFiber,
    WildSeeds,
    Wheat,
    WarmBread,
    FishingRod,
    RawFish,
    GrilledFish,
}

impl ItemKind {
    pub const fn encode(self) -> (u8, u8) {
        match self {
            ItemKind::Block(b) => (0, b.as_u8()),
            ItemKind::WildBerries => (1, 0),
            ItemKind::RoastedBerries => (2, 0),
            ItemKind::HeartyStew => (3, 0),
            ItemKind::PlantFiber => (4, 0),
            ItemKind::WildSeeds => (5, 0),
            ItemKind::Wheat => (6, 0),
            ItemKind::WarmBread => (7, 0),
            ItemKind::FishingRod => (8, 0),
            ItemKind::RawFish => (9, 0),
            ItemKind::GrilledFish => (10, 0),
        }
    }

    pub const fn decode(tag: u8, sub: u8) -> Option<Self> {
        match tag {
            0 => match BlockType::from_u8(sub) {
                Some(b) => Some(ItemKind::Block(b)),
                None => None,
            },
            1 => Some(ItemKind::WildBerries),
            2 => Some(ItemKind::RoastedBerries),
            3 => Some(ItemKind::HeartyStew),
            4 => Some(ItemKind::PlantFiber),
            5 => Some(ItemKind::WildSeeds),
            6 => Some(ItemKind::Wheat),
            7 => Some(ItemKind::WarmBread),
            8 => Some(ItemKind::FishingRod),
            9 => Some(ItemKind::RawFish),
            10 => Some(ItemKind::GrilledFish),
            _ => None,
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            ItemKind::Block(b) => b.display_name(),
            ItemKind::WildBerries => "Wild Berries",
            ItemKind::RoastedBerries => "Roasted Berries",
            ItemKind::HeartyStew => "Hearty Stew",
            ItemKind::PlantFiber => "Plant Fiber",
            ItemKind::WildSeeds => "Wild Seeds",
            ItemKind::Wheat => "Golden Wheat",
            ItemKind::WarmBread => "Warm Bread",
            ItemKind::FishingRod => "Fishing Rod",
            ItemKind::RawFish => "River Trout",
            ItemKind::GrilledFish => "Grilled Trout",
        }
    }

    pub const fn swatch_rgb(self) -> [f32; 3] {
        match self {
            ItemKind::Block(b) => b.swatch_rgb(),
            ItemKind::WildBerries => [0.55, 0.16, 0.34],
            ItemKind::RoastedBerries => [0.72, 0.25, 0.28],
            ItemKind::HeartyStew => [0.76, 0.44, 0.20],
            ItemKind::PlantFiber => [0.56, 0.62, 0.32],
            ItemKind::WildSeeds => [0.66, 0.58, 0.30],
            ItemKind::Wheat => [0.88, 0.74, 0.28],
            ItemKind::WarmBread => [0.78, 0.54, 0.26],
            ItemKind::FishingRod => [0.54, 0.42, 0.28],
            ItemKind::RawFish => [0.34, 0.60, 0.64],
            ItemKind::GrilledFish => [0.74, 0.48, 0.28],
        }
    }

    pub const fn as_block(self) -> Option<BlockType> {
        match self {
            ItemKind::Block(b) => Some(b),
            _ => None,
        }
    }

    /// Returns `(hunger_restore, warmth_restore)` if the item is edible.
    pub const fn food_value(self) -> Option<(f32, f32)> {
        match self {
            ItemKind::WildBerries => Some((14.0, 2.0)),
            ItemKind::RoastedBerries => Some((30.0, 12.0)),
            ItemKind::GrilledFish => Some((42.0, 16.0)),
            ItemKind::WarmBread => Some((45.0, 18.0)),
            ItemKind::HeartyStew => Some((55.0, 26.0)),
            _ => None,
        }
    }

    /// Maps a broken block in the world to what the player gathers.
    pub const fn drop_for_block(block: BlockType) -> Option<(ItemKind, u32)> {
        match block {
            BlockType::Air | BlockType::Water => None,
            BlockType::Grass | BlockType::Farmland => Some((ItemKind::Block(BlockType::Dirt), 1)),
            BlockType::Stone => Some((ItemKind::Block(BlockType::Cobblestone), 1)),
            BlockType::OakLeaves | BlockType::PineLeaves | BlockType::BirchLeaves => {
                Some((ItemKind::PlantFiber, 1))
            }
            BlockType::BerryBush => Some((ItemKind::WildBerries, 2)),
            BlockType::CropSprout | BlockType::CropGrowing => Some((ItemKind::WildSeeds, 1)),
            BlockType::CropMature => Some((ItemKind::Wheat, 2)),
            other => Some((ItemKind::Block(other), 1)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemStack {
    pub kind: ItemKind,
    pub count: u32,
}

#[derive(Resource)]
pub struct Inventory {
    pub hotbar: [Option<ItemStack>; HOTBAR_SIZE],
    pub bag: Vec<ItemStack>,
    pub selected_slot: usize,
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            hotbar: [
                Some(ItemStack {
                    kind: ItemKind::Block(BlockType::TimberPlank),
                    count: 24,
                }),
                Some(ItemStack {
                    kind: ItemKind::Block(BlockType::OakLog),
                    count: 12,
                }),
                Some(ItemStack {
                    kind: ItemKind::Block(BlockType::Cobblestone),
                    count: 16,
                }),
                Some(ItemStack {
                    kind: ItemKind::Block(BlockType::Thatch),
                    count: 16,
                }),
                Some(ItemStack {
                    kind: ItemKind::Block(BlockType::Glass),
                    count: 8,
                }),
                Some(ItemStack {
                    kind: ItemKind::Block(BlockType::Campfire),
                    count: 1,
                }),
                Some(ItemStack {
                    kind: ItemKind::Block(BlockType::Bedroll),
                    count: 1,
                }),
                Some(ItemStack {
                    kind: ItemKind::Block(BlockType::Lantern),
                    count: 4,
                }),
                Some(ItemStack {
                    kind: ItemKind::WildSeeds,
                    count: 8,
                }),
            ],
            bag: vec![ItemStack {
                kind: ItemKind::WildBerries,
                count: 6,
            }],
            selected_slot: 0,
        }
    }
}

impl Inventory {
    pub fn selected_stack(&self) -> Option<ItemStack> {
        self.hotbar[self.selected_slot % HOTBAR_SIZE]
    }

    pub fn count_of(&self, kind: ItemKind) -> u32 {
        let hotbar_sum: u32 = self
            .hotbar
            .iter()
            .flatten()
            .filter(|s| s.kind == kind)
            .map(|s| s.count)
            .sum();
        let bag_sum: u32 = self
            .bag
            .iter()
            .filter(|s| s.kind == kind)
            .map(|s| s.count)
            .sum();
        hotbar_sum + bag_sum
    }

    pub fn add_item(&mut self, kind: ItemKind, mut amount: u32) {
        if amount == 0 {
            return;
        }

        // 1. Top up existing stacks in hotbar
        for slot in &mut self.hotbar {
            if let Some(stack) = slot {
                if stack.kind == kind && stack.count < MAX_STACK {
                    let add = amount.min(MAX_STACK - stack.count);
                    stack.count += add;
                    amount -= add;
                    if amount == 0 {
                        return;
                    }
                }
            }
        }

        // 2. Top up existing stacks in bag
        for stack in &mut self.bag {
            if stack.kind == kind && stack.count < MAX_STACK {
                let add = amount.min(MAX_STACK - stack.count);
                stack.count += add;
                amount -= add;
                if amount == 0 {
                    return;
                }
            }
        }

        // 3. Fill empty hotbar slots first so gathered items are immediately usable
        for slot in &mut self.hotbar {
            if slot.is_none() {
                let add = amount.min(MAX_STACK);
                *slot = Some(ItemStack { kind, count: add });
                amount -= add;
                if amount == 0 {
                    return;
                }
            }
        }

        // 4. Push remaining into bag
        while amount > 0 {
            let add = amount.min(MAX_STACK);
            self.bag.push(ItemStack { kind, count: add });
            amount -= add;
        }
    }

    pub fn remove_item(&mut self, kind: ItemKind, amount: u32) -> bool {
        if self.count_of(kind) < amount {
            return false;
        }
        let mut remaining = amount;

        // Pull from bag first so hotbar layout stays stable
        let mut i = 0;
        while i < self.bag.len() && remaining > 0 {
            if self.bag[i].kind == kind {
                let take = remaining.min(self.bag[i].count);
                self.bag[i].count -= take;
                remaining -= take;
                if self.bag[i].count == 0 {
                    self.bag.remove(i);
                    continue;
                }
            }
            i += 1;
        }

        // Then pull from hotbar
        for slot in &mut self.hotbar {
            if remaining == 0 {
                break;
            }
            if let Some(stack) = slot {
                if stack.kind == kind {
                    let take = remaining.min(stack.count);
                    stack.count -= take;
                    remaining -= take;
                    if stack.count == 0 {
                        *slot = None;
                    }
                }
            }
        }

        true
    }

    pub fn consume_selected(&mut self, count: u32) -> bool {
        let idx = self.selected_slot % HOTBAR_SIZE;
        let Some(stack) = &mut self.hotbar[idx] else {
            return false;
        };
        if stack.count < count {
            return false;
        }
        stack.count -= count;
        if stack.count == 0 {
            self.hotbar[idx] = None;
        }
        true
    }

    /// Consumes the best available food item in inventory and returns `(item_name, hunger, warmth)`.
    pub fn eat_best_food(&mut self) -> Option<(&'static str, f32, f32)> {
        for candidate in [
            ItemKind::HeartyStew,
            ItemKind::WarmBread,
            ItemKind::GrilledFish,
            ItemKind::RoastedBerries,
            ItemKind::WildBerries,
        ] {
            if self.count_of(candidate) > 0 && self.remove_item(candidate, 1) {
                if let Some((hunger, warmth)) = candidate.food_value() {
                    return Some((candidate.display_name(), hunger, warmth));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_remove_items_across_hotbar_and_bag() {
        let mut inv = Inventory::default();
        let before = inv.count_of(ItemKind::PlantFiber);
        inv.add_item(ItemKind::PlantFiber, 12);
        assert_eq!(inv.count_of(ItemKind::PlantFiber), before + 12);
        assert!(inv.remove_item(ItemKind::PlantFiber, 5));
        assert_eq!(inv.count_of(ItemKind::PlantFiber), before + 7);
        assert!(!inv.remove_item(ItemKind::PlantFiber, 999));
    }
}
