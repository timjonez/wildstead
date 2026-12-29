use bevy::prelude::*;

use crate::world::block::BlockType;

use super::inventory::{Inventory, ItemKind};

#[derive(Debug, Clone, Copy)]
pub struct Recipe {
    pub name: &'static str,
    pub ingredients: &'static [(ItemKind, u32)],
    pub output: (ItemKind, u32),
    pub needs_campfire: bool,
}

pub const RECIPES: &[Recipe] = &[
    Recipe {
        name: "Timber Planks (Oak)",
        ingredients: &[(ItemKind::Block(BlockType::OakLog), 1)],
        output: (ItemKind::Block(BlockType::TimberPlank), 4),
        needs_campfire: false,
    },
    Recipe {
        name: "Timber Planks (Pine)",
        ingredients: &[(ItemKind::Block(BlockType::PineLog), 1)],
        output: (ItemKind::Block(BlockType::TimberPlank), 4),
        needs_campfire: false,
    },
    Recipe {
        name: "Timber Planks (Birch)",
        ingredients: &[(ItemKind::Block(BlockType::BirchLog), 1)],
        output: (ItemKind::Block(BlockType::TimberPlank), 4),
        needs_campfire: false,
    },
    Recipe {
        name: "Thatch Roofing",
        ingredients: &[(ItemKind::PlantFiber, 3)],
        output: (ItemKind::Block(BlockType::Thatch), 4),
        needs_campfire: false,
    },
    Recipe {
        name: "Clay Brick",
        ingredients: &[
            (ItemKind::Block(BlockType::Dirt), 2),
            (ItemKind::Block(BlockType::Sand), 1),
        ],
        output: (ItemKind::Block(BlockType::ClayBrick), 4),
        needs_campfire: false,
    },
    Recipe {
        name: "Campfire",
        ingredients: &[
            (ItemKind::Block(BlockType::OakLog), 2),
            (ItemKind::Block(BlockType::Cobblestone), 3),
        ],
        output: (ItemKind::Block(BlockType::Campfire), 1),
        needs_campfire: false,
    },
    Recipe {
        name: "Wool Bedroll",
        ingredients: &[
            (ItemKind::PlantFiber, 4),
            (ItemKind::Block(BlockType::TimberPlank), 2),
        ],
        output: (ItemKind::Block(BlockType::Bedroll), 1),
        needs_campfire: false,
    },
    Recipe {
        name: "Brass Lantern",
        ingredients: &[
            (ItemKind::Block(BlockType::TimberPlank), 2),
            (ItemKind::Block(BlockType::Glass), 1),
        ],
        output: (ItemKind::Block(BlockType::Lantern), 2),
        needs_campfire: false,
    },
    Recipe {
        name: "Wild Seeds",
        ingredients: &[(ItemKind::PlantFiber, 2)],
        output: (ItemKind::WildSeeds, 3),
        needs_campfire: false,
    },
    Recipe {
        name: "Window Glass (Fire)",
        ingredients: &[(ItemKind::Block(BlockType::Sand), 2)],
        output: (ItemKind::Block(BlockType::Glass), 4),
        needs_campfire: true,
    },
    Recipe {
        name: "Roasted Berries (Fire)",
        ingredients: &[(ItemKind::WildBerries, 2)],
        output: (ItemKind::RoastedBerries, 2),
        needs_campfire: true,
    },
    Recipe {
        name: "Warm Bread (Fire)",
        ingredients: &[(ItemKind::Wheat, 2)],
        output: (ItemKind::WarmBread, 1),
        needs_campfire: true,
    },
    Recipe {
        name: "Fishing Rod",
        ingredients: &[
            (ItemKind::Block(BlockType::OakLog), 2),
            (ItemKind::PlantFiber, 2),
        ],
        output: (ItemKind::FishingRod, 1),
        needs_campfire: false,
    },
    Recipe {
        name: "Grilled Trout (Fire)",
        ingredients: &[(ItemKind::RawFish, 1)],
        output: (ItemKind::GrilledFish, 1),
        needs_campfire: true,
    },
    Recipe {
        name: "Hearty Stew (Fire)",
        ingredients: &[(ItemKind::WildBerries, 3), (ItemKind::PlantFiber, 1)],
        output: (ItemKind::HeartyStew, 1),
        needs_campfire: true,
    },
];

impl Recipe {
    pub fn can_craft(&self, inv: &Inventory, near_campfire: bool) -> bool {
        if self.needs_campfire && !near_campfire {
            return false;
        }
        self.ingredients
            .iter()
            .all(|&(kind, req)| inv.count_of(kind) >= req)
    }

    pub fn craft(&self, inv: &mut Inventory, near_campfire: bool) -> bool {
        if !self.can_craft(inv, near_campfire) {
            return false;
        }
        for &(kind, req) in self.ingredients {
            inv.remove_item(kind, req);
        }
        inv.add_item(self.output.0, self.output.1);
        true
    }
}

#[derive(Resource, Default)]
pub struct CraftingMenuState {
    pub open: bool,
    pub near_campfire: bool,
}

#[derive(Resource, Default)]
pub struct CozyToast {
    pub message: Option<String>,
    pub timer: f32,
}

impl CozyToast {
    pub fn show(&mut self, msg: impl Into<String>) {
        self.message = Some(msg.into());
        self.timer = 3.2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campfire_recipes_require_fire_proximity() {
        let mut inv = Inventory::default();
        let roasted = RECIPES
            .iter()
            .find(|r| r.output.0 == ItemKind::RoastedBerries)
            .expect("roasted berries recipe");

        assert!(!roasted.can_craft(&inv, false));
        assert!(roasted.can_craft(&inv, true));
        assert!(roasted.craft(&mut inv, true));
        assert_eq!(inv.count_of(ItemKind::RoastedBerries), 2);
    }
}
