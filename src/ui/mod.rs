use bevy::prelude::*;

use crate::atmosphere::sky::WorldClock;
use crate::player::controller::{CursorState, Player};
use crate::player::interaction::SelectedBlock;
use crate::wildlife::Animal;
use crate::world::block::HOTBAR_BLOCKS;
use crate::world::VoxelWorld;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud)
            .add_systems(Update, (update_hotbar_ui, update_status_ui));
    }
}

#[derive(Component)]
struct HotbarSlot(usize);

#[derive(Component)]
struct SelectedLabel;

#[derive(Component)]
struct Crosshair;

#[derive(Component)]
struct PauseHint;

#[derive(Component)]
struct CoordsText;

fn setup_hud(mut commands: Commands) {
    // Root full-screen overlay
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        })
        .with_children(|root| {
            // Top-left minimal coordinates
            root.spawn((
                CoordsText,
                Text::new("Wildstead"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgba(0.97, 0.96, 0.92, 0.9)),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(12.0),
                    left: Val::Px(14.0),
                    ..default()
                },
            ));

            // Center crosshair (hidden until mouse captured)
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
                        BackgroundColor(Color::srgba(0.08, 0.10, 0.09, 0.72)),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            Text::new("Click to explore  •  WASD move  •  LMB break  •  RMB place  •  Esc release"),
                            TextFont {
                                font_size: 15.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.95, 0.94, 0.89)),
                        ));
                    });
            });

            // Bottom hotbar container
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(18.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|bottom| {
                bottom.spawn((
                    SelectedLabel,
                    Text::new(HOTBAR_BLOCKS[0].display_name()),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.97, 0.95, 0.90, 0.95)),
                ));

                bottom
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(6.0),
                            padding: UiRect::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.09, 0.10, 0.09, 0.68)),
                        BorderRadius::all(Val::Px(10.0)),
                    ))
                    .with_children(|bar| {
                        for (idx, block) in HOTBAR_BLOCKS.iter().enumerate() {
                            let rgb = block.swatch_rgb();
                            bar.spawn((
                                HotbarSlot(idx),
                                Node {
                                    width: Val::Px(42.0),
                                    height: Val::Px(42.0),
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
                                    Node {
                                        width: Val::Px(26.0),
                                        height: Val::Px(26.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(rgb[0], rgb[1], rgb[2])),
                                    BorderRadius::all(Val::Px(4.0)),
                                ));
                            });
                        }
                    });
            });
        });
}

fn update_hotbar_ui(
    selected: Res<SelectedBlock>,
    mut slot_query: Query<(&HotbarSlot, &mut BorderColor)>,
    mut label_query: Query<&mut Text, With<SelectedLabel>>,
) {
    if !selected.is_changed() {
        return;
    }

    for (slot, mut border) in &mut slot_query {
        if slot.0 == selected.slot {
            *border = BorderColor(Color::srgb(0.96, 0.88, 0.62));
        } else {
            *border = BorderColor(Color::srgba(0.45, 0.45, 0.43, 0.45));
        }
    }

    if let Ok(mut text) = label_query.get_single_mut() {
        text.0 = selected.block().display_name().to_string();
    }
}

fn update_status_ui(
    cursor: Res<CursorState>,
    world: Res<VoxelWorld>,
    clock: Res<WorldClock>,
    player_query: Query<&Transform, With<Player>>,
    animals_query: Query<&Animal>,
    mut crosshair_query: Query<&mut Visibility, (With<Crosshair>, Without<PauseHint>)>,
    mut hint_query: Query<&mut Visibility, (With<PauseHint>, Without<Crosshair>)>,
    mut coords_query: Query<&mut Text, With<CoordsText>>,
) {
    if let Ok(mut vis) = crosshair_query.get_single_mut() {
        *vis = if cursor.captured {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if let Ok(mut vis) = hint_query.get_single_mut() {
        *vis = if cursor.captured {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }

    if let (Ok(transform), Ok(mut text)) = (
        player_query.get_single(),
        coords_query.get_single_mut(),
    ) {
        let p = transform.translation;
        text.0 = format!(
            "Wildstead  |  {}  |  XYZ: {:.0}, {:.0}, {:.0}  |  Wildlife: {}  |  Chunks: {}",
            clock.formatted_time(),
            p.x,
            p.y,
            p.z,
            animals_query.iter().count(),
            world.loaded_chunk_count()
        );
    }
}
