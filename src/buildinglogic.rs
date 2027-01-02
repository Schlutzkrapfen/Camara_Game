use bevy::prelude::*;
use lightyear::netcode::Server;
use serde::Serialize;

use crate::{
    SimTick,
    buildbuilds::{
        CHUNK_SIZE, HALF_CHUNK_SIZE, TILE_DISPLAY_SIZE, TILESET_SIZE, get_rotation_out_of_size,
    },
    enums::{FactoryType, orientation_from_u8},
    flowfield::{self, Flowfield},
    protocol::BuildingData,
    resources::{BuildingIndex, BuildingResource, SpawnItem},
    server::Buildings,
};

pub struct BuildinglogicPlugin;

impl Plugin for BuildinglogicPlugin {
    fn build(&self, app: &mut App) {}
}

pub fn buildingslogic(
    writer: &mut MessageWriter<SpawnItem>,
    tick: u64,
    mut buildingitems: ResMut<Buildings>,
    building_ind: Res<BuildingIndex>,
    building_as: Res<Assets<BuildingResource>>,
) {
    for buildings in &mut buildingitems.0 {
        if buildings.buildtick == 0 {
            buildings.buildtick = tick;
            continue;
        }
        let buildingdata = building_ind.0.get(&buildings.kind);
        let buildingdata = buildingdata.unwrap();
        let buildingdata = building_as.get(buildingdata).unwrap();
        let crafttiks = buildingdata.craft_output_ticks;
        if buildingdata.factory_type == FactoryType::Maker {
            buildings.buildprocess += 1;
            if buildings.buildprocess >= crafttiks {
                buildings.buildprocess = 0;
                spawnitems(buildingdata, buildings, writer);
            }
        }
        //if chekcinput(item){}
    }
}
//fn chekcinput(item) -> bool {
//    true
//}
pub fn start_building(
    buildingcommand: BuildingData,
    flowfield: &mut Flowfield,

    building_ind: &Res<BuildingIndex>,
    building_as: &Res<Assets<BuildingResource>>,
) {
    let buildingdata = building_ind.0.get(&buildingcommand.kind);
    let buildingdata = buildingdata.unwrap();
    let buildingdata = building_as.get(buildingdata).unwrap();

    if buildingdata.factory_type == FactoryType::Maker {
        let position = get_rotation_out_of_size(
            buildingdata.output_tile.x as i32,
            buildingdata.output_tile.y as i32,
            buildingdata.size,
            orientation_from_u8(buildingcommand.rotation),
        ) + buildingcommand.tile;

        flowfield.add_to_flowfield(
            position,
            orientation_from_u8(buildingcommand.rotation),
            true,
        );
    } else if buildingdata.factory_type == FactoryType::Transport {
        let rotation = orientation_from_u8(buildingcommand.rotation);
        flowfield.add_to_flowfield(buildingcommand.tile, rotation, false);
    }
}

fn spawnitems(
    resource: &BuildingResource,
    data: &BuildingData,
    writer: &mut MessageWriter<SpawnItem>,
) {
    let tile = get_rotation_out_of_size(
        resource.output_tile.x as i32,
        resource.output_tile.y as i32,
        resource.size,
        orientation_from_u8(data.rotation),
    ) + data.tile;
    let position = Vec2::new(tile.x as f32, tile.y as f32);
    let position = tile_to_world(position);
    writer.write(SpawnItem {
        id: 0, // replace with the item this building produces
        position: position,
    });
}

fn tile_to_world(tile: Vec2) -> Vec2 {
    (tile + 0.5 - HALF_CHUNK_SIZE) * TILE_DISPLAY_SIZE.x as f32
}
