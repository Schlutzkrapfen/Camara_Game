use std::sync::Mutex;

use crate::CurrentBuildingType;
use crate::Outgoing;
use crate::SimTick;
use crate::buildbuilds::*;
use crate::flowfield;
use crate::flowfield::Flowfield;
use crate::resources::BuildingIndex;

use crate::buildbuilds::TILESET_SIZE;
use crate::buildinglogic::*;
use crate::canbuild::*;
use crate::enums::*;
use crate::protocol::*;
use crate::resources::BuildingResource;
use crate::resources::SpawnItem;
use crate::shared::*;
use bevy::gltf::gltf::animation::Property::Rotation;
use bevy::gltf::gltf::json::image;
use bevy::material::key;
use bevy::window::PrimaryWindow;
use bevy::{
    image::{ImageArrayLayout, ImageLoaderSettings},
    prelude::*,
    sprite_render::{AlphaMode2d, TileData, TileOrientation, TilemapChunk, TilemapChunkTileData},
};
use lightyear::core::tick;
use lightyear::prelude::client::*;
use lightyear::prelude::server::*;
use lightyear::prelude::*;

pub struct ExampleServerPlugin;

impl Plugin for ExampleServerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Server), (startup, setup_tilemap));
        app.add_observer(handle_new_client);
        app.add_systems(
            Update,
            (receive_position, spawn_tile, rotatie_tile, server_broadcast)
                .run_if(in_state(GameState::Server)),
        );
    }
}

/// Whenever a new client connects to the server, a new entity will get spawned in the server's world
/// with a [`Link`] component to exchange bytes with the client.
///
/// It will also have some other components:
/// - [`Connected`] (or [`Disconnected`]) to track the connection state of the link
/// - [`LinkOf`] (relationship that tracks which server the link is associated with)
///
/// You can add more components to customize how this connection, for example by adding a
/// [`ReplicationSender`] (which means that the server will replicate the state of the world to this client)
fn handle_new_client(
    trigger: On<Add<Connected>>,
    buildings: Res<Buildings>,
    state: Res<State<GameState>>,
    mut senders: Query<&mut MessageSender<AllBuildings>>,
) {
    if *state.get() != GameState::Server {
        return;
    }
    if let Ok(mut tx) = senders.get_mut(trigger.entity) {
        tx.send::<Channel1>(AllBuildings(buildings.0.clone()));
    } else {
        error!("client has no MessageSender<AllBuildings>");
    }
}

/// Drains [`Outgoing`] into an [`InputBatch`] tagged with the current tick,
/// sends it to every client (even when empty) and increments [`SimTick`].
///
/// It runs in `Update`, so the tick rate follows the frame rate.
fn server_broadcast(
    mut writer: MessageWriter<SpawnItem>,
    mut simtick: ResMut<SimTick>,
    buildings: ResMut<Buildings>,
    mut flowfield: ResMut<Flowfield>,
    building_ind: Res<BuildingIndex>,
    building_as: Res<Assets<BuildingResource>>,
    mut out: ResMut<Outgoing>,
    mut senders: Query<&mut MessageSender<InputBatch>>,
) {
    let batch = InputBatch {
        tick: simtick.0,
        commands: std::mem::take(&mut out.0),
    };

    for mut sender in &mut senders {
        sender.send::<Channel1>(batch.clone());
    }
    for input in &batch.commands {
        if let GameCommand::PlaceBuilding(building) = &input.command {
            start_building(
                building.clone(),
                &mut flowfield,
                &building_ind,
                &building_as,
            );
        }
    }

    buildingslogic(&mut writer, simtick.0, buildings, building_ind, building_as);
    simtick.0 += 1;
}
#[derive(Resource, Default)]
pub struct Buildings(pub Vec<BuildingData>);
fn startup(mut commands: Commands) -> Result {
    // start a server entity
    let server = commands
        .spawn((
            NetcodeServer::new(lightyear::netcode::server_plugin::NetcodeConfig::default()),
            // Links need a 'connection' component that provides them with a durable entity beyond a simple IP address.
            // Usually you would use something like NetcodeServer or SteamServer, but for this example
            // we will use [`RawServer`], which uses the IP as the durable network identifier for the entity
            Server,
            // you need to specify the address to bind the server to
            LocalAddr(SERVER_ADDR),
            // the transport that we will use is Udp
            ServerUdpIo,
        ))
        .id();
    // you can use triggers to start/stop the server
    commands.trigger(Start { entity: server });

    Ok(())
}
/// Places a tile at the cursor position on left click and notifies the network.
///
/// The building comes from [`CurrentBuilding`] and the rotation from `ROTATION`.
/// Nothing happens if the cursor is outside the window or the area is occupied.
/// The command is queued with player id `1`.
///
/// # Panics
///
/// Panics if the selected building is not in [`BuildingIndex`] or its asset is not loaded.
fn spawn_tile(
    mut query: Query<(&TilemapChunk, &mut TilemapChunkTileData), With<GridMap>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut buildings: ResMut<Buildings>,
    building_ind: Res<BuildingIndex>,
    tick: Res<SimTick>,
    assets: Res<Assets<BuildingResource>>,
    mut out: ResMut<Outgoing>,

    current: Res<CurrentBuildingType>, // ...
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
    let buildingdata = building_ind.0.get(&current.0); // Option<&Handle<BuildingResource>>
    let buildingdata = buildingdata.unwrap(); // &Handle<BuildingResource>
    let buildingdata = assets.get(buildingdata).unwrap();
    let positiontile = buildingdata.position_tilemap;
    let size = buildingdata.size;
    let tile = chunk.tile_display_size.as_vec2();
    let total = chunk.chunk_size.as_vec2() * tile;

    // origine in alto a sinistra del chunk (chunk centrato in 0,0)
    let local = Vec2::new(world_pos.x + total.x / 2.0, world_pos.y + total.y / 2.0);
    let cell = (local / tile).floor().as_ivec2();

    if !area_is_free(chunk, &data, cell, size) {
        info!("something is in the way");
        return;
    }

    let building = BuildingData {
        kind: buildingdata.id,
        tile: cell,
        rotation: orientation_to_u8(*ROTATION.lock().unwrap()),
        buildtick: 0,
        buildprocess: 0,
    };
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
    //for

    let com = InputCommand {
        player: 1 as u8,
        command: GameCommand::PlaceBuilding(building.clone()),
    };
    out.0.push(com);
    buildings.0.push(building.clone());
}

/// Marker for the tilemap entity on which buildings are drawn.
#[derive(Component)]
pub struct GridMap;

/// Handles [`GameCommand::PlaceBuilding`] messages from clients: stores the
/// building, draws it if the area is free and queues it for broadcast
/// with player id `1`.
/// # Panics
/// Panics if the client sends an unknown `kind` or its asset is not loaded.
fn receive_position(
    mut query: Query<(&TilemapChunk, &mut TilemapChunkTileData), With<GridMap>>,
    assets: Res<AssetServer>,
    mut receivers: Query<(Entity, &mut MessageReceiver<GameCommand>)>,
    mut buildings: ResMut<Buildings>,
    building_ind: Res<BuildingIndex>,
    mut out: ResMut<Outgoing>,
    building_as: Res<Assets<BuildingResource>>,
) {
    for (client, mut receiver) in &mut receivers {
        for msg in receiver.receive() {
            let GameCommand::PlaceBuilding(place): GameCommand = msg.clone() else {
                info!("Wrong comand?");
                continue;
            };
            info!(
                "Server: ricevuto {:?} with rotation {:?} client {client:?}",
                place.tile, place.rotation
            );
            let Ok((chunk, mut data)) = query.single_mut() else {
                warn!("GridMap non found!");
                continue;
            };

            let buildingdata = building_ind.0.get(&(place.clone().kind)); // Option<&Handle<BuildingResource>>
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
            buildings.0.push(place.clone());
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
            let com = InputCommand {
                player: 1 as u8,
                command: msg,
            };
            out.0.push(com);
        }
    }
}
