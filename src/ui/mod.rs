use bevy::prelude::*;

use crate::atmosphere::sky::WorldClock;
use crate::atmosphere::weather::WeatherState;
use crate::homestead::campfire::HomesteadStats;
use crate::homestead::crafting::{CozyToast, CraftingMenuState, RECIPES};
use crate::homestead::inventory::{Inventory, HOTBAR_SIZE};
use crate::player::controller::{CursorState, Player};
use crate::wildlife::Animal;
use crate::world::VoxelWorld;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud).add_systems(
            Update,
            (
                update_hotbar_ui,
                update_overlay_ui,
                update_cozy_bars_ui,
                update_crafting_menu_ui,
                handle_recipe_buttons,
            ),
        );
    }
}

#[derive(Component)]
struct HotbarSlot(usize);

#[derive(Component)]
struct HotbarSwatch(usize);

#[derive(Component)]
struct HotbarCount(usize);

#[derive(Component)]
struct SelectedLabel;

#[derive(Component)]
struct Crosshair;

#[derive(Component)]
struct PauseHint;

#[derive(Component)]
struct CoordsText;

#[derive(Component)]
struct HungerBarFill;

#[derive(Component)]
struct WarmthBarFill;

#[derive(Component)]
struct CozyBadgeText;

#[derive(Component)]
struct ToastPanel;

#[derive(Component)]
struct ToastText;

#[derive(Component)]
struct CraftingPanel;

#[derive(Component)]
struct CraftingHeaderText;

#[derive(Component)]
struct RecipeButton(usize);

fn setup_hud(mut commands: Commands) {
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        })
        .with_children(|root| {
            // Top-left minimal coordinates & clock
            root.spawn((
                CoordsText,
                Text::new("Wildstead"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgba(0.97, 0.96, 0.92, 0.92)),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(12.0),
                    left: Val::Px(14.0),
                    ..default()
                },
            ));

            // Top-center cozy toast banner
            root.spawn((
                ToastPanel,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(46.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_children(|center| {
                center
                    .spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.11, 0.12, 0.10, 0.80)),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            ToastText,
                            Text::new(""),
                            TextFont {
                                font_size: 14.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.97, 0.91, 0.72)),
                        ));
                    });
            });

            // Center crosshair
            root.spawn((
                Crosshair,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.0),
                    top: Val::Percent(50.0),
                    width: Val::Px(6.0),
                    height: Val::Px(6.0),
                    margin: UiRect {
                        left: Val::Px(-3.0),
                        top: Val::Px(-3.0),
                        ..default()
                    },
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
                BorderRadius::all(Val::Px(3.0)),
                Visibility::Hidden,
            ));

            // Click-to-play prompt
            root.spawn((
                PauseHint,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(44.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .with_children(|center| {
                center
                    .spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.08, 0.10, 0.09, 0.74)),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            Text::new(
                                "Click to explore  •  C/E craft  •  F eat  •  RMB campfire/bedroll  •  Esc release",
                            ),
                            TextFont {
                                font_size: 14.5,
                                ..default()
                            },
                            TextColor(Color::srgb(0.95, 0.94, 0.89)),
                        ));
                    });
            });

            // Crafting & Campfire overlay modal
            root.spawn((
                CraftingPanel,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_children(|overlay| {
                overlay
                    .spawn((
                        Node {
                            width: Val::Px(480.0),
                            padding: UiRect::all(Val::Px(14.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.10, 0.11, 0.10, 0.92)),
                        BorderColor(Color::srgba(0.62, 0.56, 0.42, 0.65)),
                        BorderRadius::all(Val::Px(12.0)),
                    ))
                    .with_children(|panel| {
                        panel.spawn((
                            CraftingHeaderText,
                            Text::new("Homestead Crafting  (C / Esc to close)"),
                            TextFont {
                                font_size: 17.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.96, 0.90, 0.72)),
                        ));

                        for (idx, recipe) in RECIPES.iter().enumerate() {
                            let ing_desc: String = recipe
                                .ingredients
                                .iter()
                                .map(|(k, c)| format!("{}×{}", c, k.display_name()))
                                .collect::<Vec<_>>()
                                .join(" + ");
                            let out_rgb = recipe.output.0.swatch_rgb();

                            panel
                                .spawn((
                                    Button,
                                    RecipeButton(idx),
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::SpaceBetween,
                                        border: UiRect::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.18, 0.19, 0.17, 0.90)),
                                    BorderColor(Color::srgba(0.45, 0.45, 0.40, 0.45)),
                                    BorderRadius::all(Val::Px(7.0)),
                                ))
                                .with_children(|row| {
                                    row.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(10.0),
                                        ..default()
                                    })
                                    .with_children(|left| {
                                        left.spawn((
                                            Node {
                                                width: Val::Px(18.0),
                                                height: Val::Px(18.0),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb(
                                                out_rgb[0], out_rgb[1], out_rgb[2],
                                            )),
                                            BorderRadius::all(Val::Px(4.0)),
                                        ));
                                        left.spawn((
                                            Text::new(format!(
                                                "{} ×{}",
                                                recipe.name, recipe.output.1
                                            )),
                                            TextFont {
                                                font_size: 14.0,
                                                ..default()
                                            },
                                            TextColor(Color::srgb(0.95, 0.94, 0.90)),
                                        ));
                                    });

                                    row.spawn((
                                        Text::new(ing_desc),
                                        TextFont {
                                            font_size: 12.0,
                                            ..default()
                                        },
                                        TextColor(Color::srgba(0.80, 0.78, 0.72, 0.90)),
                                    ));
                                });
                        }
                    });
            });

            // Bottom HUD: Cozy stats + selected label + 9-slot hotbar
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(16.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|bottom| {
                // Selected item name
                bottom.spawn((
                    SelectedLabel,
                    Text::new(""),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.97, 0.95, 0.90, 0.95)),
                ));

                // Gentle Hunger & Warmth bars
                bottom
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(14.0),
                        ..default()
                    })
                    .with_children(|bars| {
                        // Hunger bar
                        bars.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|h| {
                            h.spawn((
                                Text::new("Food"),
                                TextFont {
                                    font_size: 12.0,
                                    ..default()
                                },
                                TextColor(Color::srgba(0.92, 0.88, 0.78, 0.9)),
                            ));
                            h.spawn((
                                Node {
                                    width: Val::Px(92.0),
                                    height: Val::Px(8.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.10, 0.10, 0.10, 0.65)),
                                BorderRadius::all(Val::Px(4.0)),
                            ))
                            .with_children(|track| {
                                track.spawn((
                                    HungerBarFill,
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.68, 0.56, 0.28)),
                                    BorderRadius::all(Val::Px(4.0)),
                                ));
                            });
                        });

                        // Warmth bar
                        bars.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|w| {
                            w.spawn((
                                Text::new("Warmth"),
                                TextFont {
                                    font_size: 12.0,
                                    ..default()
                                },
                                TextColor(Color::srgba(0.95, 0.82, 0.70, 0.9)),
                            ));
                            w.spawn((
                                Node {
                                    width: Val::Px(92.0),
                                    height: Val::Px(8.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.10, 0.10, 0.10, 0.65)),
                                BorderRadius::all(Val::Px(4.0)),
                            ))
                            .with_children(|track| {
                                track.spawn((
                                    WarmthBarFill,
                                    Node {
                                        width: Val::Percent(85.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.86, 0.48, 0.22)),
                                    BorderRadius::all(Val::Px(4.0)),
                                ));
                            });
                        });

                        // Cozy indicator
                        bars.spawn((
                            CozyBadgeText,
                            Text::new("Cozy"),
                            TextFont {
                                font_size: 12.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.96, 0.84, 0.52)),
                        ));
                    });

                // 9-slot hotbar
                bottom
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(6.0),
                            padding: UiRect::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.09, 0.10, 0.09, 0.72)),
                        BorderRadius::all(Val::Px(10.0)),
                    ))
                    .with_children(|bar| {
                        for idx in 0..HOTBAR_SIZE {
                            bar.spawn((
                                HotbarSlot(idx),
                                Node {
                                    width: Val::Px(46.0),
                                    height: Val::Px(46.0),
                                    border: UiRect::all(Val::Px(2.5)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.16, 0.17, 0.16, 0.85)),
                                BorderColor(Color::srgba(0.45, 0.45, 0.43, 0.5)),
                                BorderRadius::all(Val::Px(6.0)),
                            ))
                            .with_children(|slot| {
                                slot.spawn((
                                    HotbarSwatch(idx),
                                    Node {
                                        width: Val::Px(26.0),
                                        height: Val::Px(26.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::NONE),
                                    BorderRadius::all(Val::Px(4.0)),
                                ));
                                slot.spawn((
                                    HotbarCount(idx),
                                    Text::new(""),
                                    TextFont {
                                        font_size: 11.0,
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.98, 0.97, 0.93)),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        right: Val::Px(3.0),
                                        bottom: Val::Px(1.0),
                                        ..default()
                                    },
                                ));
                            });
                        }
                    });
            });
        });
}

fn update_hotbar_ui(
    inventory: Res<Inventory>,
    mut slot_q: Query<(&HotbarSlot, &mut BorderColor)>,
    mut swatch_q: Query<(&HotbarSwatch, &mut BackgroundColor)>,
    mut count_q: Query<(&HotbarCount, &mut Text), Without<SelectedLabel>>,
    mut label_q: Query<&mut Text, With<SelectedLabel>>,
) {
    if !inventory.is_changed() {
        return;
    }

    for (slot, mut border) in &mut slot_q {
        if slot.0 == inventory.selected_slot {
            *border = BorderColor(Color::srgb(0.96, 0.88, 0.62));
        } else {
            *border = BorderColor(Color::srgba(0.45, 0.45, 0.43, 0.45));
        }
    }

    for (swatch, mut bg) in &mut swatch_q {
        if let Some(stack) = inventory.hotbar[swatch.0] {
            let rgb = stack.kind.swatch_rgb();
            *bg = BackgroundColor(Color::srgb(rgb[0], rgb[1], rgb[2]));
        } else {
            *bg = BackgroundColor(Color::NONE);
        }
    }

    for (count, mut text) in &mut count_q {
        if let Some(stack) = inventory.hotbar[count.0] {
            text.0 = stack.count.to_string();
        } else {
            text.0.clear();
        }
    }

    if let Ok(mut text) = label_q.get_single_mut() {
        text.0 = inventory
            .selected_stack()
            .map(|s| format!("{} ({})", s.kind.display_name(), s.count))
            .unwrap_or_else(|| "Empty Hand".to_string());
    }
}

#[allow(clippy::too_many_arguments)]
fn update_overlay_ui(
    cursor: Res<CursorState>,
    world: Res<VoxelWorld>,
    clock: Res<WorldClock>,
    weather: Res<WeatherState>,
    crafting: Res<CraftingMenuState>,
    toast: Res<CozyToast>,
    player_query: Query<&Transform, With<Player>>,
    animals_query: Query<&Animal>,
    mut crosshair_q: Query<&mut Visibility, (With<Crosshair>, Without<PauseHint>, Without<ToastPanel>)>,
    mut hint_q: Query<&mut Visibility, (With<PauseHint>, Without<Crosshair>, Without<ToastPanel>)>,
    mut toast_panel_q: Query<&mut Visibility, (With<ToastPanel>, Without<Crosshair>, Without<PauseHint>)>,
    mut toast_text_q: Query<&mut Text, (With<ToastText>, Without<CoordsText>)>,
    mut coords_q: Query<&mut Text, (With<CoordsText>, Without<ToastText>)>,
) {
    if let Ok(mut vis) = crosshair_q.get_single_mut() {
        *vis = if cursor.captured && !crafting.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if let Ok(mut vis) = hint_q.get_single_mut() {
        *vis = if !cursor.captured && !crafting.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if let (Ok(mut vis), Ok(mut txt)) = (toast_panel_q.get_single_mut(), toast_text_q.get_single_mut()) {
        if let Some(msg) = &toast.message {
            *vis = Visibility::Visible;
            txt.0 = msg.clone();
        } else {
            *vis = Visibility::Hidden;
        }
    }

    if let (Ok(transform), Ok(mut text)) = (player_query.get_single(), coords_q.get_single_mut()) {
        let p = transform.translation;
        text.0 = format!(
            "Wildstead  |  {}  |  {}  |  XYZ: {:.0}, {:.0}, {:.0}  |  Wildlife: {}  |  Chunks: {}",
            clock.formatted_time(),
            weather.current.display_name(),
            p.x,
            p.y,
            p.z,
            animals_query.iter().count(),
            world.loaded_chunk_count()
        );
    }
}

fn update_cozy_bars_ui(
    stats: Res<HomesteadStats>,
    crafting: Res<CraftingMenuState>,
    mut cozy_q: Query<&mut Text, With<CozyBadgeText>>,
    mut hunger_q: Query<&mut Node, (With<HungerBarFill>, Without<WarmthBarFill>)>,
    mut warmth_q: Query<&mut Node, (With<WarmthBarFill>, Without<HungerBarFill>)>,
) {
    if let Ok(mut node) = hunger_q.get_single_mut() {
        node.width = Val::Percent(stats.hunger.clamp(0.0, 100.0));
    }
    if let Ok(mut node) = warmth_q.get_single_mut() {
        node.width = Val::Percent(stats.warmth.clamp(0.0, 100.0));
    }
    if let Ok(mut txt) = cozy_q.get_single_mut() {
        txt.0 = if crafting.near_campfire {
            "By Fire".to_string()
        } else if stats.cozy {
            "Cozy".to_string()
        } else if stats.warmth < 45.0 {
            "Chilly".to_string()
        } else {
            "Exploring".to_string()
        };
    }
}

fn update_crafting_menu_ui(
    crafting: Res<CraftingMenuState>,
    inventory: Res<Inventory>,
    mut panel_q: Query<&mut Visibility, With<CraftingPanel>>,
    mut header_q: Query<&mut Text, With<CraftingHeaderText>>,
    mut btn_q: Query<(&RecipeButton, &Interaction, &mut BackgroundColor, &mut BorderColor)>,
) {
    if let Ok(mut vis) = panel_q.get_single_mut() {
        *vis = if crafting.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if !crafting.open {
        return;
    }

    if let Ok(mut header) = header_q.get_single_mut() {
        header.0 = if crafting.near_campfire {
            "Homestead & Campfire Crafting  (Near Fire • C/Esc to close)".to_string()
        } else {
            "Homestead Crafting  (Stand near a Campfire to cook/smelt • C/Esc to close)".to_string()
        };
    }

    for (recipe_btn, interaction, mut bg, mut border) in &mut btn_q {
        let recipe = &RECIPES[recipe_btn.0];
        let craftable = recipe.can_craft(&inventory, crafting.near_campfire);
        if !craftable {
            *bg = BackgroundColor(Color::srgba(0.13, 0.13, 0.13, 0.65));
            *border = BorderColor(Color::srgba(0.32, 0.32, 0.30, 0.35));
        } else {
            match *interaction {
                Interaction::Pressed => {
                    *bg = BackgroundColor(Color::srgba(0.34, 0.42, 0.28, 0.95));
                    *border = BorderColor(Color::srgb(0.96, 0.88, 0.62));
                }
                Interaction::Hovered => {
                    *bg = BackgroundColor(Color::srgba(0.26, 0.32, 0.22, 0.95));
                    *border = BorderColor(Color::srgb(0.86, 0.80, 0.56));
                }
                Interaction::None => {
                    *bg = BackgroundColor(Color::srgba(0.20, 0.24, 0.18, 0.92));
                    *border = BorderColor(Color::srgba(0.55, 0.62, 0.45, 0.65));
                }
            }
        }
    }
}

fn handle_recipe_buttons(
    crafting: Res<CraftingMenuState>,
    mut inventory: ResMut<Inventory>,
    mut toast: ResMut<CozyToast>,
    interaction_q: Query<(&Interaction, &RecipeButton), Changed<Interaction>>,
) {
    if !crafting.open {
        return;
    }

    for (interaction, btn) in &interaction_q {
        if *interaction == Interaction::Pressed {
            let recipe = &RECIPES[btn.0];
            if recipe.craft(&mut inventory, crafting.near_campfire) {
                toast.show(format!(
                    "Crafted {} ×{}",
                    recipe.output.0.display_name(),
                    recipe.output.1
                ));
            } else if recipe.needs_campfire && !crafting.near_campfire {
                toast.show("Stand near a lit Campfire to craft this.");
            } else {
                toast.show("Not enough materials.");
            }
        }
    }
}
