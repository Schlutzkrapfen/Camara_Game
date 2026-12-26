use bevy::prelude::*;
use lightyear::netcode::Server;
use serde::Serialize;

use crate::{
    SimTick,
    resources::{BuildingIndex, BuildingResource},
    server::Buildings,
};

pub struct BuildinglogicPlugin;

impl Plugin for BuildinglogicPlugin {
    fn build(&self, app: &mut App) {}
}

pub fn spawnitem(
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
        buildings.buildprocess += 1;
        if buildings.buildprocess >= crafttiks {}
    }
    //if chekcinput(item){}
}
//fn chekcinput(item) -> bool {
//    true
//}
