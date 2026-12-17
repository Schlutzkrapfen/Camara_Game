//! The client plugin.
use crate::BuildingGrid;
use crate::CurrentBuilding;
use crate::SimTick;
use crate::buildbuilds::*;
use crate::buildings::BuildingIndex;
use crate::buildings::BuildingResource;
use crate::canbuild::area_is_free;
use crate::enums::*;
use crate::protocol::*;
use crate::server::GridMap;
use crate::shared::*;
use bevy::window::PrimaryWindow;
use bevy::{
    image::{ImageArrayLayout, ImageLoaderSettings},
    prelude::*,
    sprite_render::{AlphaMode2d, TileData, TileOrientation, TilemapChunk, TilemapChunkTileData},
};
use core::net::Ipv4Addr;
use core::net::{IpAddr, SocketAddr};
use lightyear::netcode::{Key, NetcodeClient};
use lightyear::prelude::client::*;
use lightyear::prelude::*;
use rand::Rng;
use std::sync::Mutex;

pub struct ExampleClientPlugin;

const CLIENT_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 4000);

impl Plugin for ExampleClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Client), (startup, setup_tilemap));
        app.add_systems(
            Update,
            (
                receive_all_buildings,
                spawn_tile,
                check_connection,
                rotatie_tile_client,
                handle_input_batches,
            )
                .run_if(in_state(GameState::Client)),
        );
    }
}
fn rotatie_tile_client(keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::KeyR) {
        let mut orientation = ROTATION.lock().unwrap();
        *orientation = next_orientation(*orientation);
    }
}

fn startup(mut commands: Commands) -> Result {
    let mut rng = rand::rng();
    let auth = Authentication::Manual {
        server_addr: SERVER_ADDR,
        client_id: rng.random(),
        private_key: PRIVATE_KEY,
        protocol_id: PROTOCOL_ID,
    };

    let client = commands
        .spawn((
            Client::default(),
            LocalAddr(CLIENT_ADDR),
            PeerAddr(SERVER_ADDR),
            Link::default(),
            ReplicationReceiver::default(),
            UdpIo::default(),
            NetcodeClient::new(
                auth,
                lightyear::netcode::client_plugin::NetcodeConfig::default(),
            )
            .unwrap(),
        ))
        .id();

    commands.trigger(Connect { entity: client });

    Ok(())
}

fn setup_tilemap(mut commands: Commands, assets: Res<AssetServer>) {
    let chunk_size = UVec2::splat(100);
    let tile_display_size = UVec2::splat(100);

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
fn rotatie_tile(keyboard: Res<ButtonInput<KeyCode>>) {
    if keyboard.just_pressed(KeyCode::KeyR) {
        let mut orientation = ROTATION.lock().unwrap();
        *orientation = next_orientation(*orientation);
    }
}
fn spawn_tile(
    mut query: Query<(&TilemapChunk, &mut TilemapChunkTileData), With<GridMap>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut sender: Single<&mut MessageSender<GameCommand>>,
    building_ind: Res<BuildingIndex>,
    assets: Res<Assets<BuildingResource>>,
    building_as: Res<Assets<BuildingResource>>,
    current: Res<CurrentBuilding>, // ...
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    let (camera, camera_transform) = camera.into_inner();

    // cursor_position() is None if the cursor is outside the window
    let Some(cursor_pos) = window.cursor_position() else {
        return;
    };

    // Window coords -> world coords
    let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) else {
        return;
    };

    let Ok((chunk, mut data)) = query.single_mut() else {
        error!("GridMap non found!");
        return;
    };
    // origine in alto a sinistra del chunk (chunk centrato in 0,0)

    let buildingdata = building_ind.0.get(&current.0); // Option<&Handle<BuildingResource>>
    let buildingdata = buildingdata.unwrap(); // &Handle<BuildingResource>
    let buildingdata = building_as.get(buildingdata).unwrap();
    let size = buildingdata.size;
    let id = buildingdata.id;
    let positiontile = buildingdata.position_tilemap;
    let tile = chunk.tile_display_size.as_vec2();
    let total = chunk.chunk_size.as_vec2() * tile;
    let local = Vec2::new(world_pos.x + total.x / 2.0, world_pos.y + total.y / 2.0);
    let cell = (local / tile).floor().as_ivec2();

    if !area_is_free(chunk, &data, cell, size) {
        info!("something is in the way");
        return;
    }
    let building = BuildingData {
        kind: id,
        tile: cell,
        rotation: orientation_to_u8(*ROTATION.lock().unwrap()),
    };
    sender.send::<Channel1>(GameCommand::PlaceBuilding(building));

    place_tiles(
        chunk,
        &mut data,
        cell,
        *ROTATION.lock().unwrap(),
        positiontile,
        size,
        false,
        false,
    );
}
fn log_connected(query: Query<Entity, Added<Connected>>) {
    for entity in &query {
        println!("client: connected! entity {:?}", entity);
    }
}
fn check_connection(q: Query<Entity, (With<Client>, Added<Connected>)>) {
    for e in &q {
        info!("✅ connection stable {e:?}");
    }
}

fn handle_input_batches(
    mut receivers: Query<(Entity, &mut MessageReceiver<InputBatch>)>,
    cur_tick: Res<SimTick>,
    building_ind: Res<BuildingIndex>,
    building_as: Res<Assets<BuildingResource>>,
    mut query: Query<(&TilemapChunk, &mut TilemapChunkTileData), With<GridMap>>,
    bulding_grid: Res<BuildingGrid>,
) {
    for (entity, mut receiver) in &mut receivers {
        for batch in receiver.receive() {
            let Ok((chunk, mut data)) = query.single_mut() else {
                warn!("GridMap non found!");
                continue;
            };

            let batch_tick = batch.tick;
            let batch_com = batch.commands;

            for input in batch_com {
                let GameCommand::PlaceBuilding(place) = &input.command else {
                    continue;
                };

                let buildingdata = building_ind.0.get(&(place.clone().kind as u32)); // Option<&Handle<BuildingResource>>
                let buildingdata = buildingdata.unwrap(); // &Handle<BuildingResource>
                let buildingdata = building_as.get(buildingdata).unwrap();
                let positiontile = buildingdata.position_tilemap;
                let size = buildingdata.size;
                let tile = chunk.tile_display_size.as_vec2();
                let total = chunk.chunk_size.as_vec2() * tile;

                if !area_is_free(chunk, &data, place.tile, size) {
                    info!("something is in the way");
                    return;
                }
                place_tiles(
                    chunk,
                    &mut data,
                    place.tile,
                    orientation_from_u8(place.rotation),
                    positiontile,
                    size,
                    false,
                    false,
                );
            }
            //for (who, command) in batch.commands {
            //    let GameCommand::PlaceBuilding(place) = command else {
            //        continue;
            //    };

            // exec_tick: the tick this command should run on
            // who: the PlayerSlot that issued it
            // place: the inner PlaceBuilding data
        }
    }
}

fn receive_all_buildings(
    mut receivers: Query<&mut MessageReceiver<AllBuildings>>,
    mut map: Query<(&TilemapChunk, &mut TilemapChunkTileData), With<GridMap>>,
    building_ind: Res<BuildingIndex>,
    building_as: Res<Assets<BuildingResource>>,
) {
    let Ok((chunk, mut data)) = map.single_mut() else {
        error!("No Tilemap Found");
        return;
    };

    for mut rx in &mut receivers {
        for AllBuildings(list) in rx.receive() {
            for building in list {
                let buildingdata = building_ind.0.get(&(building.kind as u32)); // Option<&Handle<BuildingResource>>
                let buildingdata = buildingdata.unwrap(); // &Handle<BuildingResource>
                let buildingdata = building_as.get(buildingdata).unwrap();
                let positiontile = buildingdata.position_tilemap;
                let size = buildingdata.size;
                place_tiles(
                    chunk,
                    &mut data,
                    building.tile,
                    orientation_from_u8(building.rotation),
                    positiontile,
                    size,
                    false,
                    false,
                );
                // write the tile into `data` from b.tile, b.kind, b.rotation
            }
        }
    }
}
