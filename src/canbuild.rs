use crate::{
    CurrentBuilding,
    buildbuilds::{ROTATION, place_tiles},
    buildings::BuildingIndex,
    server::GridMap,
};
use bevy::{
    image::{ImageArrayLayout, ImageLoaderSettings},
    prelude::*,
    sprite_render::{AlphaMode2d, TileData, TileOrientation, TilemapChunk, TilemapChunkTileData},
    window::{PrimaryMonitor, PrimaryWindow},
};

use crate::buildings::BuildingResource;

use crate::{buildbuilds::TILESET_SIZE, enums::GameState};
pub struct CanBuildPlugin;

impl Plugin for CanBuildPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Server), setup_tilemap);
        app.add_systems(OnEnter(GameState::Client), setup_tilemap);
        app.add_systems(Update, (update_preview).run_if(in_state(GameState::Server)));
        app.add_systems(Update, (update_preview).run_if(in_state(GameState::Client)));
    }
}
#[derive(Component)]
struct PrevieMap;

#[derive(Component)]
struct RightWrong;
fn setup_tilemap(mut commands: Commands, assets: Res<AssetServer>) {
    let chunk_size = UVec2::new(136, 136);

    let tile_display_size = UVec2::new(100, 100);

    let tile_data: Vec<Option<TileData>> = vec![None; chunk_size.element_product() as usize];

    commands.spawn((
        PrevieMap,
        TilemapChunk {
            chunk_size,
            tile_display_size,
            tileset: assets
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.array_layout = Some(ImageArrayLayout::GridCount {
                        columns: (TILESET_SIZE.x),
                        rows: (TILESET_SIZE.y),
                    });
                })
                .load::<Image>("tileset.png"),
            alpha_mode: AlphaMode2d::Blend,
        },
        TilemapChunkTileData(tile_data.clone()),
        Transform::default(),
    ));
    commands.spawn((
        RightWrong,
        TilemapChunk {
            chunk_size,
            tile_display_size,
            tileset: assets
                .load_builder()
                .with_settings(|settings: &mut ImageLoaderSettings| {
                    settings.array_layout = Some(ImageArrayLayout::GridCount {
                        columns: (2),
                        rows: (1),
                    });
                })
                .load::<Image>("Right_Wrong.png"),
            alpha_mode: AlphaMode2d::Blend,
        },
        TilemapChunkTileData(tile_data),
        Transform::default(),
    ));
}

fn update_preview(
    mut query: Query<
        (&TilemapChunk, &mut TilemapChunkTileData),
        (With<PrevieMap>, Without<RightWrong>),
    >,
    mut query1: Query<
        (&TilemapChunk, &mut TilemapChunkTileData),
        (With<RightWrong>, Without<PrevieMap>),
    >,
    mut query2: Query<
        (&TilemapChunk, &mut TilemapChunkTileData),
        (With<GridMap>, Without<PrevieMap>, Without<RightWrong>),
    >,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera2d>>,
    building_ind: Res<BuildingIndex>,
    assets: Res<Assets<BuildingResource>>,
    current: Res<CurrentBuilding>,
) {
    let Ok((chunk, mut data)) = query.single_mut() else {
        return;
    };
    let Ok((chunk1, mut data1)) = query1.single_mut() else {
        return;
    };
    let Ok((chunk2, data2)) = query2.single_mut() else {
        return;
    };

    // Clear last frame's preview
    data.0.fill(None);
    data1.0.fill(None);

    let (camera, camera_transform) = camera.into_inner();
    let Some(cursor_pos) = window.cursor_position() else {
        return;
    };
    let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) else {
        return;
    };

    let Some(handle) = building_ind.0.get(&current.0) else {
        return;
    };
    let Some(building) = assets.get(handle) else {
        return;
    };

    let rotation = *ROTATION.lock().unwrap();
    let size = building.size;
    let position = building.position_tilemap;

    place_tiles(
        chunk, &mut data, world_pos, rotation, position,
        // tile index to write instead of the building's own tile
        size, true, false,
    );
    let tile = chunk2.tile_display_size.as_vec2();
    let total = chunk2.chunk_size.as_vec2() * tile;

    // origine in alto a sinistra del chunk (chunk centrato in 0,0)
    let local = Vec2::new(world_pos.x + total.x / 2.0, world_pos.y + total.y / 2.0);
    let cell = (local / tile).floor().as_ivec2();
    let building: UVec2 = if area_is_free(chunk2, &data2, cell, size) {
        UVec2::new(0, 0)
    } else {
        UVec2::new(1, 0)
    };
    place_tiles(
        chunk1, &mut data1, world_pos, rotation, building,
        // tile index to write instead of the building's own tile
        size, true, true,
    );
}

// Placeholder: replace with your real overlap/bounds check

pub fn area_is_free(
    chunk: &TilemapChunk,
    data: &TilemapChunkTileData,
    origin: IVec2,
    size: UVec2,
) -> bool {
    for dy in 0..size.y {
        for dx in 0..size.x {
            let p = origin + IVec2::new(dx as i32, dy as i32);
            // out of bounds counts as blocked

            if is_occupied(chunk, data, p) {
                return false;
            }
        }
    }
    true
}
fn tile_at<'a>(
    chunk: &TilemapChunk,
    data: &'a TilemapChunkTileData,
    pos: IVec2,
) -> Option<&'a TileData> {
    if pos.x >= chunk.chunk_size.x as i32 || pos.y >= chunk.chunk_size.y as i32 {
        return None;
    }
    let idx = (pos.y * chunk.chunk_size.x as i32 + pos.x) as usize;
    data.0.get(idx)?.as_ref()
}

fn is_occupied(chunk: &TilemapChunk, data: &TilemapChunkTileData, pos: IVec2) -> bool {
    tile_at(chunk, data, pos).is_some()
}
