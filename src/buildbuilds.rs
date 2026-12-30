use std::char::UNICODE_VERSION;
use std::sync::Mutex;

use bevy::image::ImageArrayLayout;
use bevy::image::ImageLoaderSettings;
use bevy::image::TextureChannelLayout::Rgba;
use bevy::prelude::*;
pub struct BuildingBuildsPlugin;

pub const FIXED_TIMESTEP_HZ: f64 = 64.0;
pub const TILESET_SIZE: UVec2 = UVec2::new(20, 4);
pub const CHUNK_SIZE: UVec2 = UVec2::splat(136);
pub const HALF_CHUNK_SIZE: f32 = 68.0;
pub const TILE_DISPLAY_SIZE: UVec2 = UVec2::splat(100);

pub static ROTATION: Mutex<TileOrientation> = Mutex::new(TileOrientation::Default);

use bevy::sprite_render::{
    AlphaMode2d, TileData, TileOrientation, TilemapChunk, TilemapChunkTileData,
};

use crate::enums::next_orientation;
use crate::server::GridMap;
pub fn build(
    chunk: &TilemapChunk,
    data: &mut TilemapChunkTileData,
    grid_pos: UVec2,
    tile_pos: UVec2,
    rotation: TileOrientation,
    transparent: bool,
) {
    if grid_pos.x >= chunk.chunk_size.x || grid_pos.y >= chunk.chunk_size.y {
        return;
    }

    let index = (grid_pos.y * chunk.chunk_size.x + grid_pos.x) as usize;
    let tilest_cur = change_position_to_tileset_index(tile_pos);

    if transparent {
        data.0[index] = Some(TileData {
            tileset_index: tilest_cur,
            color: Color::srgba(1.0, 1.0, 1.0, 0.5),
            visible: true,
            orientation: rotation,
        });
        return;
    } else {
        data.0[index] = Some(TileData {
            tileset_index: tilest_cur,
            color: Color::WHITE,
            visible: true,
            orientation: rotation,
        });
    }

    info!(
        "build at postion {:?} with rotation {:?}",
        grid_pos, rotation
    );
}
pub fn place_tiles(
    chunk: &TilemapChunk,
    data: &mut TilemapChunkTileData,
    position: IVec2,
    rotation: TileOrientation,
    tile_pos: UVec2,
    size: UVec2,
    transparent: bool,
    single_tile: bool,
) {
    for x in 0..size.x {
        for y in 0..size.y {
            let cur_pos: IVec2 = IVec2::new(position.x + x as i32, position.y + y as i32);
            let rotated_tile = get_rotation_out_of_size(x as i32, y as i32, size, rotation);

            let cur_tile_pos = if single_tile {
                tile_pos
            } else {
                let r = get_rotation_out_of_size(x as i32, y as i32, size, rotation);
                UVec2::new(
                    (r.x + tile_pos.x as i32) as u32,
                    (r.y + tile_pos.y as i32) as u32,
                )
            };

            build(
                chunk,
                data,
                cur_pos.as_uvec2(),
                cur_tile_pos,
                rotation,
                transparent,
            );
        }
    }
}

pub fn get_rotation_out_of_size(x: i32, y: i32, size: UVec2, rotation: TileOrientation) -> IVec2 {
    match rotation {
        TileOrientation::Rotate90 => IVec2::new(y, x),
        TileOrientation::Rotate180 => IVec2::new(size.x as i32 - 1 - x, y),
        TileOrientation::Rotate270 => IVec2::new(size.y as i32 - y - 1, size.x as i32 - 1 - x),
        _ => IVec2::new(x, size.y as i32 - y - 1),
    }
}

fn change_position_to_tileset_index(pos: UVec2) -> u16 {
    (pos.y * TILESET_SIZE.x + pos.x) as u16
}
pub fn rotatie_tile(keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::KeyR) {
        let mut orientation = ROTATION.lock().unwrap();
        *orientation = next_orientation(*orientation);
    }
}
/// Spawns an empty [`TilemapChunk`] that uses `tileset.png`,
/// split into a [`TILESET_SIZE`] grid.
pub fn setup_tilemap(mut commands: Commands, assets: Res<AssetServer>) {
    let chunk_size = CHUNK_SIZE;
    let tile_display_size = TILE_DISPLAY_SIZE;

    let tile_data: Vec<Option<TileData>> = vec![None; chunk_size.element_product() as usize];

    commands.spawn((
        GridMap,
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
        TilemapChunkTileData(tile_data),
        Transform::default(),
    ));
}
