use crate::{
    CurrentBuilding,
    buildbuilds::{ROTATION, place_tiles},
    buildings::BuildingIndex,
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
    place_tiles(
        chunk1,
        &mut data1,
        world_pos,
        rotation,
        uvec2(0, 0),
        // tile index to write instead of the building's own tile
        size,
        true,
        true,
    );
}

// Placeholder: replace with your real overlap/bounds check
