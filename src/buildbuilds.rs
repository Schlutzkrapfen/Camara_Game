use std::char::UNICODE_VERSION;
use std::sync::Mutex;

use bevy::image::TextureChannelLayout::Rgba;
use bevy::prelude::*;
pub struct BuildingBuildsPlugin;

pub const FIXED_TIMESTEP_HZ: f64 = 64.0;
pub const TILEDISPLAYSIZE: UVec2 = UVec2::splat(100);
pub const TILESET_SIZE: UVec2 = UVec2::new(20, 4);

pub static ROTATION: Mutex<TileOrientation> = Mutex::new(TileOrientation::Default);

use bevy::sprite_render::{
    AlphaMode2d, TileData, TileOrientation, TilemapChunk, TilemapChunkTileData,
};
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
    position: Vec2,
    rotation: TileOrientation,
    tile_pos: UVec2,
    size: UVec2,
    transparent: bool,
    single_tile: bool,
) {
    let tile = chunk.tile_display_size.as_vec2();
    let total = chunk.chunk_size.as_vec2() * tile;

    // origine in alto a sinistra del chunk (chunk centrato in 0,0)
    let local = Vec2::new(position.x + total.x / 2.0, position.y + total.y / 2.0);
    let cell = (local / tile).floor().as_ivec2();
    for x in 0..size.x {
        for y in 0..size.y {
            let cur_pos: IVec2 = IVec2::new(cell.x + x as i32, cell.y + y as i32);
            let rotated_tile = get_rotation_out_of_size(x as f32, y as f32, size, rotation);

            let cur_tile_pos = if single_tile {
                tile_pos
            } else {
                let r = get_rotation_out_of_size(x as f32, y as f32, size, rotation);
                UVec2::new(
                    (r.x + tile_pos.x as f32) as u32,
                    (r.y + tile_pos.y as f32) as u32,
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

pub fn get_rotation_out_of_size(x: f32, y: f32, size: UVec2, rotation: TileOrientation) -> Vec2 {
    match rotation {
        TileOrientation::Rotate90 => vec2(y, x),
        TileOrientation::Rotate180 => vec2(size.x as f32 - 1.0 - x, y),
        TileOrientation::Rotate270 => vec2(size.y as f32 - y - 1.0, size.x as f32 - 1.0 - x),
        _ => vec2(x, size.y as f32 - y - 1.0),
    }
}

fn change_position_to_tileset_index(pos: UVec2) -> u16 {
    (pos.y * TILESET_SIZE.x + pos.x) as u16
}

fn area_is_free(
    chunk: &TilemapChunk,
    data: &TilemapChunkTileData,
    origin: UVec2,
    size: UVec2,
) -> bool {
    for dy in 0..size.y {
        for dx in 0..size.x {
            let p = origin + UVec2::new(dx, dy);
            // out of bounds counts as blocked
            if p.x >= chunk.chunk_size.x || p.y >= chunk.chunk_size.y {
                return false;
            }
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
    pos: UVec2,
) -> Option<&'a TileData> {
    if pos.x >= chunk.chunk_size.x || pos.y >= chunk.chunk_size.y {
        return None;
    }
    let idx = (pos.y * chunk.chunk_size.x + pos.x) as usize;
    data.0.get(idx)?.as_ref()
}

fn is_occupied(chunk: &TilemapChunk, data: &TilemapChunkTileData, pos: UVec2) -> bool {
    tile_at(chunk, data, pos).is_some()
}
